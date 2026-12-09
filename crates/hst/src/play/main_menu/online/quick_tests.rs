//! B906: Online's Match asks Singles or Doubles first, the lobby opens in that mode, and the select's mode pill still
//! switches while the lobby is being found (searching again for the new mode).

use super::super::home::Row;
use super::super::{Dev, Effect, Menu, Press, Screen};
use super::*;

fn net(out: &[Effect]) -> Vec<Cmd> {
    out.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect()
}

fn online_menu() -> Menu {
    let dev = Dev::Keys;
    Menu { seats: [Some(dev), None, None, None], p1: Some(dev), net: View { cfg: Some(Online::default()), ..Default::default() }, ..Default::default() }
}

/// Match with Online on: the Singles / Doubles pick, no search yet; Doubles chosen searches for a doubles lobby.
#[test]
fn online_match_asks_singles_or_doubles_first() {
    let mut m = online_menu();
    let mut fx = Vec::new();
    m.club_online(Row::Local, &mut fx);
    assert_eq!(m.screen, Screen::Mode, "the pick first: {fx:?}");
    assert!(net(&fx).is_empty(), "no search before the pick: {fx:?}");
    let fx = m.step(Dev::Keys, Press { down: true, ..Default::default() });
    assert!(m.doubles, "{fx:?}");
    let fx = m.step(Dev::Keys, Press { ok: true, ..Default::default() });
    assert_eq!(m.screen, Screen::Chars);
    let c = net(&fx);
    assert!(matches!(&c[..], [Cmd::Quick(r)] if r.doubles && r.seats.len() == 4), "{c:?}");
}

/// ○ on the pick goes back where Online was opened from, the network let go.
#[test]
fn online_pick_back_goes_home() {
    let mut m = online_menu();
    m.club.came = Some(Row::Local);
    m.club_online(Row::Local, &mut Vec::new());
    let fx = m.step(Dev::Keys, Press { back: true, ..Default::default() });
    assert_eq!((m.screen, m.net.go), (Screen::Main, None), "{fx:?}");
    assert!(fx.contains(&Effect::Online(Fx::Off)), "{fx:?}");
}

/// While "Finding a lobby..." shows, □ (or a tap on the pill) flips Singles ↔ Doubles and searches again for that mode.
#[test]
fn pill_switches_while_finding() {
    let mut m = online_menu();
    (m.net.go, m.net.fit, m.doubles) = (Some(Go::Quick), 0, false);
    m.online_enter(&mut Vec::new());
    assert_eq!((m.screen, super::super::roster::open_line(&m)), (Screen::Chars, "Finding a lobby..."));
    assert!(m.online_can_swap(Dev::Keys), "the pill is live while searching");
    let fx = m.step(Dev::Keys, Press { page: true, ..Default::default() });
    assert!(m.doubles, "{fx:?}");
    let c = net(&fx);
    assert!(matches!(&c[..], [Cmd::Leave, Cmd::Quick(r)] if r.doubles && r.seats.len() == 4), "{c:?}");
    assert_eq!(super::super::roster::open_line(&m), "Finding a lobby...");
    // and back to singles
    let c = net(&m.step(Dev::Keys, Press { page: true, ..Default::default() }));
    assert!(matches!(&c[..], [Cmd::Leave, Cmd::Quick(r)] if !r.doubles && r.seats.len() == 2), "{c:?}");
}

/// A lobby the dropped search found or opened, come in after the switch, isn't opened (whatever its mode); the new
/// search's is.
#[test]
fn dropped_search_lobby_is_ignored() {
    let mut m = online_menu();
    (m.net.go, m.doubles) = (Some(Go::Quick), false);
    m.online_enter(&mut Vec::new());
    m.heard(Event::Status(crate::net::QUICK_LOOKING.into()));
    // Singles → Doubles → Singles before the network reads the first switch
    m.step(Dev::Keys, Press { page: true, ..Default::default() });
    m.step(Dev::Keys, Press { page: true, ..Default::default() });
    assert!(!m.doubles);
    // the first search's singles lobby comes in late: dropped though its mode matches
    m.heard(Event::Hosting);
    m.heard(Event::Room(m.room()));
    assert!(m.net.room.is_none() && !m.net.hosting, "the dropped search's lobby");
    // the doubles search starts and is dropped in turn, then the last one starts and opens its lobby
    m.heard(Event::Status(crate::net::QUICK_LOOKING.into()));
    m.heard(Event::Status(crate::net::QUICK_LOOKING.into()));
    m.heard(Event::Hosting);
    m.heard(Event::Room(m.room()));
    assert!(m.net.room.as_ref().is_some_and(|r| !r.doubles && r.seats.len() == 2) && m.net.hosting);
}

/// The search gave up and is opening its own lobby ("Creating lobby..."): the pill still switches, and the lobby
/// opened in the old mode is dropped for a new search in the new one.
#[test]
fn pill_switches_while_creating() {
    let mut m = online_menu();
    (m.net.go, m.doubles) = (Some(Go::Quick), false);
    m.online_enter(&mut Vec::new());
    m.heard(Event::Status(crate::net::QUICK_LOOKING.into()));
    m.heard(Event::Hosting);
    assert!(m.online_can_swap(Dev::Keys));
    let c = net(&m.step(Dev::Keys, Press { page: true, ..Default::default() }));
    assert!(matches!(&c[..], [Cmd::Leave, Cmd::Quick(r)] if r.doubles && r.seats.len() == 4), "{c:?}");
    assert!(m.doubles && !m.net.hosting);
    let mut old = m.room();
    (old.doubles, old.seats) = (false, old.seats[..2].to_vec());
    m.heard(Event::Room(old));
    assert!(m.net.room.is_none());
    m.heard(Event::Status(crate::net::QUICK_LOOKING.into()));
    m.heard(Event::Hosting);
    m.heard(Event::Room(m.room()));
    assert!(m.net.room.as_ref().is_some_and(|r| r.doubles && r.seats.len() == 4));
}
