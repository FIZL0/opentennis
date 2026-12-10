//! B950: Find a lobby always opens the list of lobbies to join, Online on, even with the player's own lobby kept open
//! (hosted, then Back home): the kept lobby never takes its place.

use super::super::online::{Fx, View};
use super::*;
use crate::net::{Cmd, Event, Listing, Online};

fn ok() -> Press {
    Press { ok: true, ..Default::default() }
}

fn back() -> Press {
    Press { back: true, ..Default::default() }
}

fn net(out: &[Effect]) -> Vec<Cmd> {
    out.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect()
}

/// Online on: Match (Singles) hosted from the Clubhouse (code S4AK), `guests` joined, then Back: home, the lobby kept.
fn hosting_kept(guests: &[&str]) -> Menu {
    let dev = Dev::Keys;
    let mut m = Menu {
        screen: Screen::Main,
        seats: [Some(dev), None, None, None],
        p1: Some(dev),
        net: View { cfg: Some(Online::default()), ..Default::default() },
        ..Default::default()
    };
    m.club.party = Party::Online;
    m.club.came = Some(Row::Local);
    m.club_online(Row::Local, &mut Vec::new());
    m.step(dev, ok());
    let mut room = crate::net::Room::default();
    room.names.insert("host".into(), "Player".into());
    for g in guests {
        room.names.insert((*g).into(), (*g).into());
    }
    for e in [Event::Hosting, Event::Code("TICKET".into()), Event::Short("S4AK".into()), Event::Room(room)] {
        m.heard(e);
    }
    assert_eq!((m.screen, m.net.hosting), (Screen::Chars, true));
    for _ in 0..6 {
        if m.lobby_kept() {
            break;
        }
        m.step(dev, back());
    }
    assert!(m.lobby_kept() && m.screen == Screen::Main, "the lobby kept, home");
    m
}

/// ✕ on the Find a lobby tile.
fn find_a_lobby(m: &mut Menu) -> Vec<Effect> {
    m.sel = m.main_at(Row::FindLobby);
    assert_eq!(m.main_rows()[m.sel], Row::FindLobby);
    m.step(Dev::Keys, ok())
}

fn listing(id: &str) -> Listing {
    Listing { id: id.into(), name: id.into(), court: 1, taken: 1, seats: 2, build: crate::handshake::build().into(), ..Default::default() }
}

/// The lobbies found show on the list page.
fn finds_listed(m: &mut Menu) {
    m.heard(Event::Found(vec![listing("Kim"), listing("Ann")]));
    assert_eq!(m.screen, Screen::Lobbies);
    assert_eq!(m.net.list.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["Kim", "Ann"]);
}

/// Hosting alone: Find a lobby opens the list (the lone lobby left so the search can run), not the lobby again.
#[test]
fn find_a_lobby_while_hosting_opens_the_list() {
    let mut m = hosting_kept(&[]);
    let fx = find_a_lobby(&mut m);
    assert_eq!(m.screen, Screen::Lobbies, "the lobby list, not the kept lobby: {fx:?}");
    let cmds = net(&fx);
    assert_eq!(cmds.last(), Some(&Cmd::Find), "a search goes out: {fx:?}");
    assert!(cmds.contains(&Cmd::Leave) && !m.lobby_kept() && !m.net.hosting, "the lobby left first: {fx:?}");
    assert_eq!(m.club.came, Some(Row::FindLobby));
    finds_listed(&mut m);
}

/// Hosting with someone in: Find a lobby asks first (Leave / Cancel, as switching Online off does). Cancel: home, the
/// lobby still kept; Leave: the lobby left and the list opened.
#[test]
fn find_a_lobby_with_others_in_asks_then_opens_the_list() {
    let mut m = hosting_kept(&["ass"]);
    let fx = find_a_lobby(&mut m);
    assert!(m.club.off_ask.is_some() && m.screen == Screen::Main, "asked first: {fx:?}");
    assert!(!net(&fx).contains(&Cmd::Leave) && m.lobby_kept(), "nothing left yet: {fx:?}");
    // Cancel (where the cursor starts)
    let fx = m.step(Dev::Keys, ok());
    assert!(m.club.off_ask.is_none() && m.lobby_kept() && m.screen == Screen::Main, "{fx:?}");
    assert_eq!(m.party(), Party::Online, "Online stays on");
    // again, Leave
    find_a_lobby(&mut m);
    m.step(Dev::Keys, Press { up: true, ..Default::default() });
    let fx = m.step(Dev::Keys, ok());
    assert_eq!(m.screen, Screen::Lobbies, "{fx:?}");
    let cmds = net(&fx);
    assert!(cmds.contains(&Cmd::Leave) && cmds.last() == Some(&Cmd::Find) && !m.lobby_kept(), "{fx:?}");
    assert_eq!(m.party(), Party::Online, "Online stays on");
    finds_listed(&mut m);
}

/// B1076: the Find a lobby tile's online lines (looking, none open, how many open) fit on one line beside the tile's
/// icon in full, wherever a tile goes (as F131's taglines, `tests::taglines_fit_beside_their_icons`): F131's desktop
/// windows and phones, every window from 300 x 300 to 4000 x 2400 in steps, at each Menu Size from 50 % to 150 %, with
/// and without the touch pad. (A near-4:3 window at 150 % with the pad left 104 px: the old lines were 115 and 118.)
#[test]
fn lobby_count_lines_fit_beside_the_icon() {
    use super::super::Text;
    use crate::play::glyph_sheet;
    let text = Text { msg: Vec::new(), glyphs: glyph_sheet::glyphs().map.clone(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    let d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    // the tile's online lines: looking, then none open, then a three-figure count
    let mut m = Menu { screen: Screen::Main, ..Default::default() };
    m.club.party = Party::Online;
    m.lobby_count_due(0.0, &mut Vec::new());
    let mut said = vec![tagline(&m, Row::FindLobby)];
    for list in [vec![], vec![listing("L"); 100]] {
        for _ in 0..crate::net::FINDS {
            m.lobby_count_heard(&Event::Found(list.clone()));
        }
        said.push(tagline(&m, Row::FindLobby));
        m.club.count = Default::default();
        m.lobby_count_due(0.0, &mut Vec::new());
    }
    assert!(said[0] != said[1] && said[1] != said[2] && said[2].starts_with("100"), "{said:?}");
    // (window, safe area): F131's, then the sweep
    let mut screens: Vec<([f32; 2], [f32; 4])> = vec![
        ([1920.0, 1080.0], [0.0; 4]),
        ([1280.0, 720.0], [0.0; 4]),
        ([2560.0, 1080.0], [0.0; 4]),
        ([1024.0, 768.0], [0.0; 4]),
        ([844.0, 390.0], [47.0, 0.0, 47.0, 21.0]),
        ([800.0, 360.0], [0.0; 4]),
        ([390.0, 844.0], [0.0, 47.0, 0.0, 34.0]),
    ];
    for w in (300..4000).step_by(37) {
        for h in (300..2400).step_by(41) {
            screens.push(([w as f32, h as f32], [0.0; 4]));
        }
    }
    let (mut checked, mut wide) = (0, std::collections::BTreeSet::new());
    for ([w, h], safe) in screens {
        for k in [0.5, 0.7, 0.9, 1.0, 1.13, 1.3, 1.5] {
            m.grid = super::super::safe_reach::touch_grid(bevy::math::Vec2::new(w, h), safe, k);
            for touch in [false, true] {
                let rows = m.main_rows();
                let lay = layout::lay(layout::room(&m, touch), &rows);
                for &rect in &lay.tiles {
                    let p = parts(&d, Row::FindLobby, rect);
                    if p.lines == 0 {
                        continue;
                    }
                    for s in &said {
                        if d.width(s, TAG_SIZE) > p.tag_w {
                            wide.insert(format!("{s:?} ({:.0} px) in {:.0}", d.width(s, TAG_SIZE), p.tag_w));
                        }
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 1000, "{checked}");
    assert!(wide.is_empty(), "wider than one line: {wide:#?}");
}
