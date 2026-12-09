//! B935: an online Tournament lobby (before its draw) and a team-up lobby (Challenge, Gauntlet, Daily) opened from the
//! Clubhouse's tiles are kept like Match's: ○ out of them goes home with the lobby kept (no prompt, with others in
//! too), and the next online tile opens that same lobby again, on its own page (no new lobby, no relay connect).

use super::super::super::home::Row;
use super::super::super::{Dev, Effect, Menu, Press, Screen};
use super::super::{Fx, Online, View};
use crate::net::{Cmd, Event};

const BACK: Press = Press { back: true, ..PRESS };
const OK: Press = Press { ok: true, ..PRESS };
const PRESS: Press = Press { up: false, down: false, left: false, right: false, ok: false, back: false, card: false, prev: false, next: false, page: false, name: false, hand: false, kind_prev: false, kind_next: false, settings: false, mode: false, brain: false, brain_back: false };

fn net(out: &[Effect]) -> Vec<Cmd> {
    out.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect()
}

/// The Online toggle on, `tile` opened from the Clubhouse: its lobby hosted (code AB23), the lobby saying its mode.
fn hosted(tile: Row) -> Menu {
    let dev = Dev::Keys;
    let mut m = Menu { screen: Screen::Main, seats: [Some(dev), None, None, None], p1: Some(dev), net: View { cfg: Some(Online::default()), ..Default::default() }, ..Default::default() };
    m.party_flip(&mut Vec::new());
    m.club.came = Some(tile);
    m.club_online(tile, &mut Vec::new());
    if tile == Row::Tournament {
        // F76: Singles or Doubles first
        m.step(dev, OK);
    }
    let mut r = m.room();
    r.tour = tile == Row::Tournament;
    r.team = match tile {
        Row::Challenge => crate::net::TEAM_CHALLENGE,
        Row::Gauntlet => crate::net::TEAM_GAUNTLET,
        Row::Daily => crate::net::daily::TEAM_DAILY,
        _ => 0,
    };
    for e in [Event::Hosting, Event::Code("TICKET".into()), Event::Short("AB23".into()), Event::Room(r)] {
        m.heard(e);
    }
    m.cup_page_follow();
    assert_eq!((m.net.short.as_str(), m.net.room.is_some()), ("AB23", true), "{tile:?}");
    m
}

/// Another person joins the lobby.
fn guest_joins(m: &mut Menu) {
    let mut r = m.net.room.clone().unwrap();
    r.names.insert("g1".into(), "Sam".into());
    m.heard(Event::Room(r));
    m.cup_page_follow();
}

/// ○ pressed until home (at most a few); never a leave prompt on the way.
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

/// An online tile pressed again from home.
fn tile_again(m: &mut Menu, tile: Row) -> Vec<Effect> {
    let mut fx = Vec::new();
    m.online_prep(Dev::Keys, &mut fx);
    m.club.came = Some(tile);
    m.club_online(tile, &mut fx);
    fx
}

#[test]
fn a_tournament_lobby_is_kept_and_its_page_comes_back() {
    let mut m = hosted(Row::Tournament);
    assert!(m.cup_page() && m.screen == Screen::Tournament);
    guest_joins(&mut m);
    let fx = back_home(&mut m);
    assert!(m.lobby_kept(), "{fx:?}");
    assert_eq!(net(&fx), [Cmd::SteppedAway(true)], "the lobby and its connection stay: {fx:?}");
    assert!(!m.tour.online, "the offline Tournament isn't the online cup's while it's kept");
    for tile in [Row::Tournament, Row::Local] {
        let fx = tile_again(&mut m, tile);
        assert_eq!(net(&fx), [Cmd::SteppedAway(false)], "{tile:?}: no new lobby, no relay connect: {fx:?}");
        assert_eq!((m.screen, m.net.short.as_str(), m.net.hosting), (Screen::Tournament, "AB23", true), "{tile:?}");
        assert!(m.cup_page(), "{tile:?}: the cup's Who's playing? again");
        m.cup_page_follow();
        assert!(m.tour.entry.entrants.iter().any(|e| e.peer == "g1"), "the guest still on it");
        back_home(&mut m);
        assert!(m.lobby_kept());
    }
}

#[test]
fn team_up_lobbies_are_kept_and_reopened() {
    for tile in [Row::Challenge, Row::Gauntlet, Row::Daily] {
        let mut m = hosted(tile);
        guest_joins(&mut m);
        let fx = back_home(&mut m);
        assert!(m.lobby_kept(), "{tile:?}: {fx:?}");
        assert_eq!(net(&fx), [Cmd::SteppedAway(true)], "{tile:?}: {fx:?}");
        let fx = tile_again(&mut m, tile);
        assert_eq!(net(&fx), [Cmd::SteppedAway(false)], "{tile:?}: no new lobby: {fx:?}");
        assert_eq!((m.screen, m.net.short.as_str()), (Screen::Chars, "AB23"), "{tile:?}");
        assert!(m.net.room.as_ref().is_some_and(|r| r.team != 0), "{tile:?}: still the team-up lobby");
    }
}

#[test]
fn a_cup_under_way_still_asks_before_leaving() {
    let mut m = hosted(Row::Tournament);
    guest_joins(&mut m);
    let mut r = m.net.room.clone().unwrap();
    r.cup = "drawn".into();
    m.heard(Event::Room(r));
    assert!(!m.keepable(), "a drawn cup is under way, like a started match");
}

#[test]
fn a_guest_on_a_tournament_lobbys_page_keeps_it() {
    use super::super::super::legend::{Act, acts};
    let mut m = Menu { net: View { cfg: Some(Online::default()), ..Default::default() }, ..Default::default() };
    m.cup_sample(true);
    m.screen = Screen::Tournament;
    assert!(!m.net.hosting && m.cup_page());
    let back = |m: &Menu| acts(m, Dev::Keys).into_iter().find(|(a, _)| *a == Act::Back).map(|(_, l)| l);
    assert_eq!(back(&m).as_deref(), Some("Back"));
    let fx = back_home(&mut m);
    assert!(m.lobby_kept(), "{fx:?}");
    assert_eq!(net(&fx), [Cmd::SteppedAway(true)], "{fx:?}");
    let fx = tile_again(&mut m, Row::Local);
    assert_eq!(net(&fx), [Cmd::SteppedAway(false)], "{fx:?}");
    assert!(m.screen == Screen::Tournament && m.cup_page(), "the host's Who's playing? again");
}
