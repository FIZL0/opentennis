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
