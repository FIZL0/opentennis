//! B815: Back out of the page a home tile or pill opened lands on that tile, every one of them; arriving from the
//! title screen lands on the first tile.

use super::*;

/// A step as the live menu takes it: the press, then the frame's `club_return`.
fn step(m: &mut Menu, k: Press) {
    m.step(Dev::Keys, k);
    m.club_return();
}

fn ok() -> Press {
    Press { ok: true, ..Default::default() }
}

fn back() -> Press {
    Press { back: true, ..Default::default() }
}

/// ✕ on home row `r` (who's playing `party`), then Back until home again: the cursor is on `r`.
fn back_lands_on(mut m: Menu, party: Party, r: Row) {
    m.club.party = party;
    m.sel = m.main_at(r);
    assert_eq!(m.main_rows()[m.sel], r, "{r:?} on home");
    step(&mut m, ok());
    assert!(m.screen != Screen::Main || m.saved.open, "{r:?} ({party:?}) opened nothing");
    for _ in 0..8 {
        if m.screen == Screen::Main && !m.saved.open {
            break;
        }
        step(&mut m, back());
    }
    assert_eq!(m.screen, Screen::Main, "{r:?} ({party:?}): Back never came home");
    assert_eq!(m.main_rows()[m.sel], r, "{r:?} ({party:?})");
}

fn home() -> Menu {
    Menu { screen: Screen::Main, seats: [Some(Dev::Keys), None, None, None], p1: Some(Dev::Keys), ..Default::default() }
}

#[test]
fn back_returns_to_match() {
    back_lands_on(home(), Party::Solo, Row::Local);
    back_lands_on(home(), Party::Friends, Row::Local);
}

#[test]
fn back_returns_to_tournament() {
    back_lands_on(home(), Party::Solo, Row::Tournament);
    back_lands_on(home(), Party::Friends, Row::Tournament);
}

#[test]
fn back_returns_to_challenge() {
    back_lands_on(home(), Party::Solo, Row::Challenge);
}

#[test]
fn back_returns_to_gauntlet() {
    back_lands_on(home(), Party::Solo, Row::Gauntlet);
}

#[test]
fn back_returns_to_daily() {
    back_lands_on(home(), Party::Solo, Row::Daily);
}

#[test]
fn back_returns_to_continue() {
    let m = Menu { p1: Some(Dev::Keys), ..super::super::continue_screen::tests::with_saves(2) };
    back_lands_on(m, Party::Solo, Row::Continue);
}

#[test]
fn back_returns_to_the_pills() {
    for r in [Row::Settings, Row::Extras] {
        back_lands_on(home(), Party::Solo, r);
    }
}

/// With Online on the switch: every mode tile, Find a lobby and Mods.
#[test]
fn back_returns_to_online_tiles() {
    for r in [Row::Local, Row::Tournament, Row::Challenge, Row::Gauntlet, Row::Daily, Row::FindLobby, Row::Mods] {
        back_lands_on(home(), Party::Online, r);
    }
}

/// M209: the Mods tile (bottom right, where Join by code was) opens the Mods page, and Back comes home on it; no Mods
/// pill is left top right.
#[test]
fn mods_tile_opens_mods_and_back_returns_to_it() {
    let mut m = home();
    let rows = m.main_rows();
    let tiles: Vec<Row> = shown(&rows).into_iter().map(|p| p.1).collect();
    assert_eq!(tiles.last(), Some(&Row::Mods));
    let lay = lay(m.grid.view, &rows);
    assert!(lay.pills.iter().all(|p| rows[p.0] != Row::Mods) && !rows.contains(&Row::JoinCode));
    m.sel = m.main_at(Row::Mods);
    step(&mut m, ok());
    assert_eq!(m.screen, Screen::Mods);
    back_lands_on(home(), Party::Solo, Row::Mods);
}

/// A page that sends the cursor elsewhere on its way home (Tournament's own Back used to land on Match) is put right;
/// moving off the tile before leaving forgets it.
#[test]
fn the_tile_wins_over_the_page() {
    let mut m = home();
    m.sel = m.main_at(Row::Tournament);
    step(&mut m, ok());
    assert_ne!(m.screen, Screen::Main);
    (m.screen, m.sel) = (Screen::Main, m.main_at(Row::Local));
    m.club_return();
    assert_eq!(m.main_rows()[m.sel], Row::Tournament);
    // home again: the cursor is free
    m.sel = m.main_at(Row::Gauntlet);
    m.club_return();
    assert_eq!(m.main_rows()[m.sel], Row::Gauntlet);
}

/// Back to the title screen and Start again: the first tile, not the one opened before.
#[test]
fn from_the_title_the_first_tile() {
    let mut m = home();
    m.sel = m.main_at(Row::Gauntlet);
    step(&mut m, ok());
    m.splash_back();
    m.club_return();
    (m.screen, m.sel) = (Screen::Main, 0);
    m.club_return();
    assert_eq!((m.sel, m.main_rows()[0]), (0, Row::Local));
}

/// The user's case: Tournament with a cup under way opens its Standings; Back, then Save & quit, came home on Match.
#[test]
fn a_cup_saved_and_quit_comes_home_on_tournament() {
    use crate::play::tournament::{Cup, Entry};
    let mut m = home();
    let mut e = Entry::default();
    e.add("Dad");
    m.tour.cup = Some(Cup::draw(e, 42));
    m.sel = m.main_at(Row::Tournament);
    step(&mut m, ok());
    assert_eq!(m.screen, Screen::Tournament);
    step(&mut m, back());
    assert_eq!(m.tour.quit, Some(0), "the Quit the cup? pop-up on Save & quit");
    step(&mut m, ok());
    assert_eq!((m.screen, m.main_rows()[m.sel]), (Screen::Main, Row::Tournament));
}

/// Arriving from the title (the cursor on the first row): the first tile is drawn chosen, inside an opaque white-edged
/// rim wider than the tile on every side, so a tile always shows highlighted.
#[test]
fn arriving_the_first_tile_wears_the_rim() {
    use super::super::{Tex, Text};
    let text = Text { msg: Vec::new(), glyphs: Default::default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    let mut m = home();
    m.sel = 0;
    let rows = m.main_rows();
    let lay = lay(m.grid.view, &rows);
    let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    tiles(&mut d, &m, &text, &rows, m.sel, &lay, 0.0);
    let [x, y, w, h] = lay.tiles[0];
    let rim = d.out.iter().any(|q| {
        let [qx, qy, qw, qh] = q.dst;
        q.tex == Tex::Solid && q.rgb == WHITE && q.alpha >= 128.0 && qx < x - 4.0 && qy < y - 4.0 && qx + qw > x + w + 4.0 && qy + qh > y + h + 4.0
    });
    assert!(rim, "{:?}", lay.tiles[0]);
    // the others: no rim
    let [x, y, w, h] = lay.tiles[1];
    assert!(!d.out.iter().any(|q| q.tex == Tex::Solid && q.rgb == WHITE && q.dst[0] < x - 4.0 && q.dst[0] + q.dst[2] > x + w + 4.0 && q.dst[1] < y && q.dst[1] + q.dst[3] > y + h));
}
