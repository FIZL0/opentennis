//! F56: the Clubhouse's way home from online pages dropped once it can't lead anywhere, the who's-playing chip on a
//! mode's deeper pages, and the header kept to the view's foot.

use super::*;
use crate::play::main_menu::online::Go;

fn home_on(r: Row) -> Menu {
    let mut m = Menu { screen: Screen::Main, ..Default::default() };
    m.sel = m.main_at(r);
    m
}

/// A Clubhouse online page's way home survives the lobby, its select and the match it launched, and is dropped once
/// the menu is home (the match quit from its pause menu) or on an offline page (one you open to online from).
#[test]
fn an_online_way_home_is_dropped_off_online_pages() {
    let mut m = home_on(Row::Local);
    m.club.came = Some(Row::Local);
    m.net.go = Some(Go::Quick);
    for screen in [Screen::Lobby, Screen::Chars, Screen::Confirm, Screen::Playing, Screen::Gauntlet] {
        m.screen = screen;
        m.club_settle();
        assert_eq!(m.club.came, Some(Row::Local), "{screen:?} online keeps it");
    }
    // the match quit, the network off: an offline page drops it
    m.net.go = None;
    for screen in [Screen::Gauntlet, Screen::Challenge, Screen::Tournament, Screen::Display] {
        m.club.came = Some(Row::Local);
        m.screen = screen;
        m.club_settle();
        assert_eq!(m.club.came, None, "{screen:?}");
    }
    // the Daily page (offline, an Online screen) and Join by code keep it; home drops it
    for (screen, kept) in [(Screen::Online, true), (Screen::Code, true), (Screen::Main, false)] {
        m.club.came = Some(Row::Daily);
        m.screen = screen;
        m.club_settle();
        assert_eq!(m.club.came.is_some(), kept, "{screen:?}");
    }
}

/// A lobby opened to online from Gauntlet's or Challenge's page goes back to that page even with an older Clubhouse
/// tile's way home left over.
#[test]
fn an_opened_lobby_goes_back_to_its_page_over_a_stale_way_home() {
    for (mode, screen) in [(crate::net::TEAM_GAUNTLET, Screen::Gauntlet), (crate::net::TEAM_CHALLENGE, Screen::Challenge)] {
        let mut m = Menu { screen: Screen::Lobby, seats: [Some(Dev::Keys), None, None, None], ..Default::default() };
        m.net.go = Some(Go::Host);
        m.net.team.open = mode;
        m.club.came = Some(Row::Local);
        let mut out = Vec::new();
        m.back_to_online(&mut out);
        assert_eq!((m.screen, m.club.came), (screen, None));
    }
}

/// The mode tile home was on names who's playing on the pages after the first (the select, the confirm), Online
/// while a lobby's up; none from a pill, on home or on Settings.
#[test]
fn deeper_mode_pages_wear_the_chip() {
    let mut m = home_on(Row::Local);
    m.club_settle();
    assert_eq!(m.page_chip(None), None, "home");
    for screen in [Screen::Mode, Screen::Chars, Screen::Confirm] {
        m.screen = screen;
        assert_eq!(m.page_chip(None), Some("Local"), "{screen:?}");
    }
    // B1158: Friends here (Challenge's toggle) never reaches the chip
    m.club.party = Party::Friends;
    assert_eq!(m.page_chip(None), Some("Local"));
    m.net.go = Some(Go::Quick);
    m.screen = Screen::Lobby;
    assert_eq!(m.page_chip(None), Some("Online"), "a lobby's up");
    m.net.go = None;
    // the pages with pills right of their title tab (`look::top`) never wear it, so none get pushed along
    for screen in [Screen::Display, Screen::ModSettings, Screen::Mods, Screen::Extras] {
        m.screen = screen;
        assert_eq!(m.page_chip(None), None, "{screen:?}");
    }
    // opened from a pill: no chip on the pages after it
    let mut m = home_on(Row::Settings);
    m.club_settle();
    m.screen = Screen::Chars;
    assert_eq!(m.page_chip(None), None);
    // the first page's label still gives it
    assert_eq!(m.page_chip(Some("Gauntlet")), Some("Local"));
}

/// The header's lines sit inside the view, over its foot (the legend strip), and under every tile and pill, on every
/// view; with every row up (the update tile, Continue, online's pills) up to Menu Size 1.25 (at 1.5 on 4:3 the tiles are at
/// their smallest and the online pills reach a few units into the header's room).
#[test]
fn the_header_keeps_to_the_view_foot() {
    let common = vec![Row::Local, Row::Tournament, Row::Challenge, Row::Gauntlet, Row::Daily, Row::Switch, Row::Settings, Row::Extras, Row::Quit];
    let every = [&common[..5], &[Row::Update, Row::Continue][..], &[Row::FindLobby, Row::Mods][..], &common[5..]].concat();
    for aspect in [16.0 / 9.0, 21.0 / 9.0, 4.0 / 3.0, 3.2, 9.0 / 19.5, 9.0 / 16.0] {
        for k in [1.0, 1.25, 1.5] {
            let view = super::super::Grid::fit_at(aspect, k).view;
            let [head, version] = header_rows(view[3]);
            assert!(version + 10.0 <= view[3] && head + 14.0 <= version, "{aspect} {k}");
            for rows in [&common, &every].into_iter().filter(|r| r.len() == common.len() || k <= 1.25) {
                let lay = lay(view, rows);
                let low = lay.tiles.iter().chain(lay.pills.iter().map(|p| &p.1)).map(|r| r[1] + r[3]).fold(f32::MIN, f32::max);
                assert!(low <= head + 0.01, "{aspect} {k} {}: {low} over the header at {head}", rows.len());
            }
        }
    }
}
