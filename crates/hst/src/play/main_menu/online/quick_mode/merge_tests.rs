//! B918: a lone Quickplay lobby that merges into another turns the host into a guest with no failure shown.

use super::super::super::{Dev, Menu, Screen};
use super::super::*;

fn hosting_quick() -> Menu {
    let dev = Dev::Keys;
    let mut m = Menu { seats: [Some(dev), None, None, None], p1: Some(dev), net: View { cfg: Some(Online::default()), ..Default::default() }, ..Default::default() };
    (m.net.go, m.net.fit, m.doubles) = (Some(Go::Quick), 0, true);
    m.online_enter(&mut Vec::new());
    m.heard(Event::Hosting);
    m.heard(Event::Short("AAAA".into()));
    let mut r = Room { doubles: true, seats: vec![None; 4], quick: true, ..Default::default() };
    r.seats[0] = seat("host");
    m.heard(Event::Room(r));
    m
}

/// Merging: no longer the host, still finding (no failure, the select stays); the other lobby's room seats it as a
/// guest with that lobby's code.
#[test]
fn a_merging_host_joins_as_a_guest() {
    let mut m = hosting_quick();
    assert!(m.net.hosting && m.net.room.is_some() && m.screen == Screen::Chars);
    m.heard(Event::Merging);
    assert!(!m.net.hosting && m.net.room.is_none() && m.net.pick_next && m.net.short.is_empty());
    assert_eq!((m.screen, m.net.fail), (Screen::Chars, None));
    m.heard(Event::Me("guest".into()));
    let mut r = Room { doubles: true, seats: vec![None; 4], short: "BBBB".into(), ..Default::default() };
    r.seats[0] = seat("host");
    r.seats[1] = seat("guest");
    m.heard(Event::Room(r));
    assert!(!m.net.hosting && m.net.room.is_some() && !m.net.pick_next);
    assert_eq!((m.net.me.as_str(), m.net.short.as_str(), m.net.fail), ("guest", "BBBB", None));
}

/// The merge's join failing is a status line only; the lobby opening again makes this machine the host again.
#[test]
fn a_failed_merge_opens_the_lobby_again() {
    let mut m = hosting_quick();
    m.heard(Event::Merging);
    m.heard(Event::Failed("Couldn't reach the host (timed out).".into()));
    assert_eq!((m.screen, m.net.fail), (Screen::Chars, None), "{}", m.net.status);
    m.heard(Event::Hosting);
    let mut r = Room { doubles: true, seats: vec![None; 4], quick: true, ..Default::default() };
    r.seats[0] = seat("host");
    m.heard(Event::Room(r));
    assert!(m.net.hosting && m.net.room.is_some() && !m.net.pick_next);
}

fn seat(peer: &str) -> Option<Seat> {
    Some(Seat { peer: peer.into(), pick: Pick::disc(0, 0) })
}
