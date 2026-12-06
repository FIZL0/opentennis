//! F87: with Online on, a mode tile opens its own page first, as with Online off; the lobby comes at the character
//! select; the pages' chip says "Joinable:" and the session's code.

use super::super::online::Fx;
use super::*;
use crate::net::{Cmd, TEAM_CHALLENGE, TEAM_GAUNTLET, daily::TEAM_DAILY};

fn online_home(r: Row) -> Menu {
    let mut m = Menu { screen: Screen::Main, seats: [Some(Dev::Keys), None, None, None], p1: Some(Dev::Keys), ..Default::default() };
    m.club.party = Party::Online;
    m.sel = m.main_at(r);
    m
}

fn ok() -> Press {
    Press { ok: true, ..Default::default() }
}

/// Online on, each mode tile lands on its own page (Match its Singles / Doubles pick, Tournament the cup's Who's
/// playing?, Challenge its match list, Gauntlet its run's page, Daily the day's page), never the lobby roster.
#[test]
fn online_mode_tiles_open_their_own_page() {
    let pages = [
        (Row::Local, Screen::Mode),
        (Row::Tournament, Screen::Tournament),
        (Row::Challenge, Screen::Challenge),
        (Row::Gauntlet, Screen::Gauntlet),
        (Row::Daily, Screen::Online),
    ];
    for (r, page) in pages {
        let mut m = online_home(r);
        let mut out = Vec::new();
        m.main_step(Dev::Keys, ok(), &mut out);
        assert_eq!(m.screen, page, "{r:?}: {out:?}");
        assert!(!out.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::TeamUp(_)) | Fx::Open(_)))), "{r:?}: no lobby yet: {out:?}");
    }
    let mut m = online_home(Row::Daily);
    m.main_step(Dev::Keys, ok(), &mut Vec::new());
    assert!(m.net.daily.open && !m.online(), "the Daily page, offline");
    // Tournament: the cup's Who's playing? (its lobby takes the joins there), never the lobby's roster
    let mut m = online_home(Row::Tournament);
    m.main_step(Dev::Keys, ok(), &mut Vec::new());
    assert!(m.cup_page() && m.tour.page == super::super::tour::Page::Setup, "{:?} {:?}", m.screen, m.tour.page);
}

/// From those pages, the way on to the character select opens the lobby in that mode instead: Challenge and Gauntlet
/// open to online, the Daily page hosts a Daily team-up (Back from it comes home on the tile).
#[test]
fn the_lobby_opens_at_the_character_select() {
    for (r, mode) in [(Row::Challenge, TEAM_CHALLENGE), (Row::Gauntlet, TEAM_GAUNTLET)] {
        let mut m = online_home(r);
        m.main_step(Dev::Keys, ok(), &mut Vec::new());
        let mut out = Vec::new();
        if mode == TEAM_CHALLENGE {
            m.contest_challenge(&mut out);
        } else {
            m.contest_gauntlet(&mut out);
        }
        assert!(out.contains(&Effect::Online(Fx::Open(mode))), "{r:?}: {out:?}");
        assert_ne!(m.screen, Screen::Chars, "{r:?}");
        assert_eq!(m.contest, None, "{r:?}: no local select set up");
    }
    let mut m = online_home(Row::Daily);
    m.main_step(Dev::Keys, ok(), &mut Vec::new());
    let mut out = Vec::new();
    assert!(m.club_lobby_at_select(TEAM_DAILY, &mut out));
    assert!(out.contains(&Effect::Online(Fx::Net(Cmd::TeamUp(TEAM_DAILY)))), "{out:?}");
    assert!(m.online() && !m.net.daily.open && m.club.came == Some(Row::Daily));
    // Online off: the select as ever
    let mut m = online_home(Row::Gauntlet);
    m.club.party = Party::Solo;
    let mut out = Vec::new();
    assert!(!m.club_lobby_at_select(TEAM_GAUNTLET, &mut out) && out.is_empty());
}

/// Played alone from that lobby (nobody joined), the page's next character selects stay here until home.
#[test]
fn played_alone_the_select_stays_here_until_home() {
    let mut m = online_home(Row::Gauntlet);
    m.main_step(Dev::Keys, ok(), &mut Vec::new());
    m.club_played_alone();
    let mut out = Vec::new();
    m.contest_gauntlet(&mut out);
    assert_eq!(m.screen, Screen::Chars, "{out:?}");
    m.screen = Screen::Main;
    m.club_settle();
    assert!(m.club_lobby_at_select(TEAM_GAUNTLET, &mut Vec::new()), "home again: the next visit opens the lobby");
}

/// Online on, the chip on a mode's pages says "Joinable: " and the session's code, in the lobby it hosts too; a lobby
/// someone else hosts says Online; Online off, Just me as before.
#[test]
fn the_chip_shows_the_code_when_online_is_on() {
    let code = format!("Joinable: {}", crate::net::session_code());
    let mut m = online_home(Row::Gauntlet);
    for label in ["Match", "Tournament", "Challenge", "Gauntlet", "Daily"] {
        assert_eq!(m.page_chip(Some(label)), Some(code.as_str()), "{label}");
    }
    m.club_settle();
    m.main_step(Dev::Keys, ok(), &mut Vec::new());
    assert_eq!(m.page_chip(None), Some(code.as_str()), "the Gauntlet page");
    // the lobby it hosts
    (m.screen, m.net.go, m.net.hosting, m.net.room) = (Screen::Lobby, Some(super::super::online::Go::Host), true, Some(Default::default()));
    assert_eq!(m.page_chip(None), Some(code.as_str()), "its own lobby");
    m.net.hosting = false;
    assert_eq!(m.page_chip(None), Some("Online"), "another's lobby");
    // the Daily page and Match's pick
    for r in [Row::Daily, Row::Local] {
        let mut m = online_home(r);
        m.club_settle();
        m.main_step(Dev::Keys, ok(), &mut Vec::new());
        assert_eq!(m.page_chip(None), Some(code.as_str()), "{r:?} on {:?}", m.screen);
    }
    let mut m = online_home(Row::Gauntlet);
    m.club.party = Party::Solo;
    assert_eq!(m.page_chip(Some("Gauntlet")), Some("Just me"));
}
