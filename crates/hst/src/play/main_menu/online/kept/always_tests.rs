//! B929: while the Clubhouse's Online toggle is on, the lobby is the same one: ○ out of it (or its select) keeps it
//! with no prompt, any online tile opens it again (no new lobby, no relay connect), and only switching the toggle off
//! leaves it (asking first while another person is in it). ○ backs out whoever is seated.

use super::super::super::home::Row;
use super::super::super::legend::{Act, acts};
use super::super::super::{Dev, Effect, Menu, Press, Screen};
use super::super::{Fx, Online, View};
use crate::net::{Cmd, Event};

const BACK: Press = Press { back: true, ..PRESS };
const OK: Press = Press { ok: true, ..PRESS };
const UP: Press = Press { up: true, ..PRESS };
const PRESS: Press = Press { up: false, down: false, left: false, right: false, ok: false, back: false, card: false, prev: false, next: false, page: false, name: false, hand: false, kind_prev: false, kind_next: false, settings: false, mode: false, brain: false, brain_back: false };

fn net(out: &[Effect]) -> Vec<Cmd> {
    out.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect()
}

/// The Online toggle on, Match opened from the Clubhouse: its lobby hosted (code AB23), on the select.
fn in_lobby() -> Menu {
    let dev = Dev::Keys;
    let mut m = Menu { screen: Screen::Main, seats: [Some(dev), None, None, None], p1: Some(dev), net: View { cfg: Some(Online::default()), ..Default::default() }, ..Default::default() };
    m.party_flip(&mut Vec::new());
    m.club.came = Some(Row::Local);
    m.club_online(Row::Local, &mut Vec::new());
    m.step(dev, OK);
    for e in [Event::Hosting, Event::Code("TICKET".into()), Event::Short("AB23".into()), Event::Room(m.room())] {
        m.heard(e);
    }
    assert_eq!((m.screen, m.net.short.as_str(), m.net.room.is_some()), (Screen::Chars, "AB23", true));
    m
}

/// ○ pressed until home (at most a few: a pick undone first); never a prompt on the way.
fn back_home(m: &mut Menu) -> Vec<Effect> {
    let mut fx = Vec::new();
    for _ in 0..4 {
        if m.screen == Screen::Main {
            break;
        }
        fx.extend(m.step(Dev::Keys, BACK));
        assert!(m.net.leave.is_none(), "no leave prompt: {fx:?}");
    }
    assert_eq!(m.screen, Screen::Main, "{fx:?}");
    fx
}

/// Another person joins the lobby.
fn guest_joins(m: &mut Menu) {
    let mut r = m.net.room.clone().unwrap();
    r.names.insert("g1".into(), "Sam".into());
    m.heard(Event::Room(r));
}

#[test]
fn back_out_keeps_the_lobby_with_no_prompt() {
    let mut m = in_lobby();
    guest_joins(&mut m);
    let fx = back_home(&mut m);
    assert!(m.lobby_kept(), "{fx:?}");
    assert_eq!(net(&fx), [Cmd::SteppedAway(true)], "the lobby and its connection stay: {fx:?}");
    assert!(!fx.contains(&Effect::Online(Fx::Off)));
}

#[test]
fn another_online_tile_reopens_the_same_lobby() {
    let mut m = in_lobby();
    back_home(&mut m);
    // B950: not Find a lobby, which opens the list (`clubhouse/tests_find_kept.rs`)
    for tile in [Row::Tournament, Row::Local] {
        let mut fx = Vec::new();
        m.online_prep(Dev::Keys, &mut fx);
        m.club.came = Some(tile);
        m.club_online(tile, &mut fx);
        assert_eq!(m.screen, Screen::Chars, "{tile:?}: {fx:?}");
        assert_eq!(net(&fx), [Cmd::SteppedAway(false)], "{tile:?}: no new lobby, no relay connect: {fx:?}");
        assert_eq!((m.net.short.as_str(), m.net.hosting), ("AB23", true));
        back_home(&mut m);
        assert!(m.lobby_kept());
    }
}

#[test]
fn the_toggle_off_leaves_alone_at_once() {
    let mut m = in_lobby();
    back_home(&mut m);
    let mut fx = Vec::new();
    m.party_flip(&mut fx);
    assert!(fx.contains(&Effect::Online(Fx::Off)), "{fx:?}");
    assert_eq!(net(&fx), [Cmd::Leave], "the lobby told before the network goes: {fx:?}");
    assert!(!m.lobby_kept() && m.net.room.is_none() && m.net.short.is_empty());
}

#[test]
fn the_toggle_off_asks_with_another_person_in() {
    let mut m = in_lobby();
    guest_joins(&mut m);
    back_home(&mut m);
    let mut fx = Vec::new();
    m.party_flip(&mut fx);
    assert!(m.club.off_ask.is_some() && !fx.contains(&Effect::Online(Fx::Off)), "asks first: {fx:?}");
    // ○ (Cancel): still on, still kept
    let fx = m.step(Dev::Keys, BACK);
    assert!(m.club.off_ask.is_none() && m.lobby_kept() && !fx.contains(&Effect::Online(Fx::Off)), "{fx:?}");
    // its default row is Cancel too
    m.party_flip(&mut Vec::new());
    let fx = m.step(Dev::Keys, OK);
    assert!(m.lobby_kept() && !fx.contains(&Effect::Online(Fx::Off)), "{fx:?}");
    // Leave
    m.party_flip(&mut Vec::new());
    m.step(Dev::Keys, UP);
    let fx = m.step(Dev::Keys, OK);
    assert!(fx.contains(&Effect::Online(Fx::Off)) && !m.lobby_kept() && m.net.room.is_none(), "{fx:?}");
    assert_eq!(net(&fx), [Cmd::Leave], "{fx:?}");
    assert_eq!(m.screen, Screen::Main);
}

#[test]
fn back_works_with_a_computer_seated_and_1p_empty() {
    for first in [true, false] {
        let mut m = in_lobby();
        (m.seats[0], m.bots[1], m.net.first) = (Some(Dev::Open), true, first);
        let fx = back_home(&mut m);
        assert!(m.lobby_kept(), "first {first}: {fx:?}");
    }
}

#[test]
fn the_legend_says_back_not_leave() {
    let mut m = in_lobby();
    let back = |m: &Menu| acts(m, Dev::Keys).into_iter().find(|(a, _)| *a == Act::Back).map(|(_, l)| l);
    assert_eq!(back(&m).as_deref(), Some("Back"), "on the select");
    (m.screen, m.sel, m.net.first) = (Screen::Lobby, 0, false);
    assert_eq!(back(&m).as_deref(), Some("Back"), "on the lobby");
}

#[test]
fn the_toggles_ask_is_drawn_and_tapped() {
    use super::super::super::pointer::{self, tests::text_with_mods};
    use super::super::super::{Bindings, drawn};
    let mut m = in_lobby();
    guest_joins(&mut m);
    back_home(&mut m);
    m.party_flip(&mut Vec::new());
    let t = text_with_mods(0);
    let d = drawn(&m, &t, &Bindings::default(), &[], 0, 0.0);
    assert!(d.hits.iter().any(|h| h.act == pointer::Act::Row(0, pointer::OK)), "Leave's row drawn");
    let fx = m.point(Dev::Keys, pointer::Act::Row(0, pointer::OK), true);
    assert!(fx.contains(&Effect::Online(Fx::Off)) && !m.lobby_kept() && m.club.off_ask.is_none(), "{fx:?}");
}
