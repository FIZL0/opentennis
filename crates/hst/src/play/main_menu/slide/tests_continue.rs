//! B933: Back out of the Continue screen, and out of the lobby a saved online match hosts from it, zooms back into the
//! Continue tile (the cursor on it), as Back does from the other tiles' pages; that lobby's title tab reads only
//! "Continue", the tile that opened it.

use super::super::continue_screen::tests::{head, with_saves};
use super::super::{Bindings, Dev, Menu, Press, Quad, Screen, clubhouse, drawn, home::Row};
use super::{Page, Slide};
use crate::play::main_menu::continue_screen::Card;
use crate::play::save_game::Mode;

fn quads(m: &Menu) -> Vec<Quad> {
    let text = super::super::pointer::tests::text_with_mods(0);
    drawn(m, &text, &Bindings::default(), &[], 0, 0.0).out
}

fn frame(m: &Menu, slide: &mut Slide) {
    slide.flow(Page::of(m), clubhouse::chosen_tile(m), quads(m), 1.0);
}

fn step(m: &mut Menu, f: impl FnOnce(&mut Press)) {
    let mut k = Press::default();
    f(&mut k);
    m.step(Dev::Keys, k);
    m.club_return();
    m.club_settle();
}

/// The menu with two saves, the first an online one (its lobby kept, on disc in `dir`), on the Continue tile.
fn menu(dir: &std::path::Path, online: bool) -> Menu {
    let mut m = with_saves(2);
    if online {
        let mut h = head(Mode::Online, 999);
        let room = crate::net::Room { doubles: false, seats: vec![None, None], ..Default::default() };
        h.setup.lobby = Some(crate::play::save_game::Lobby::of(&room));
        let path = crate::play::save_game::Saves::new(dir).write(&crate::play::save_game::MatchSave { head: h.clone(), state: vec![1, 2, 3] }).unwrap();
        m.saved.list[0] = Card { path, head: h, refusal: None };
    }
    let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], ..m };
    m.sel = m.main_at(Row::Continue);
    m
}

/// Back until home (at most 8 presses, a frame each); then the zoom under way: its tile's name.
fn back_home(m: &mut Menu, s: &mut Slide) -> Option<&'static str> {
    for _ in 0..8 {
        if m.screen == Screen::Main && !m.saved.open {
            break;
        }
        step(m, |k| k.back = true);
        frame(m, s);
    }
    assert_eq!((m.screen, m.saved.open), (Screen::Main, false), "Back came home");
    s.zoom.as_ref().filter(|z| z.homeward()).map(|z| z.tile.label)
}

#[test]
fn back_from_continue_zooms_into_its_tile() {
    let _saved = super::super::continue_screen::tests::hosted_save_lock();
    let dir = std::env::temp_dir().join(format!("hst-b933-{}", std::process::id()));
    // the Continue screen
    let mut m = menu(&dir, false);
    let mut s = Slide::default();
    frame(&m, &mut s);
    step(&mut m, |k| k.ok = true);
    assert!(m.saved.open);
    for _ in 0..60 {
        frame(&m, &mut s);
    }
    assert_eq!(back_home(&mut m, &mut s), Some("Continue"), "the zoom back from the Continue screen");
    assert_eq!(m.main_rows()[m.sel], Row::Continue);
    // the lobby an online save hosts from it
    let mut m = menu(&dir, true);
    let mut s = Slide::default();
    frame(&m, &mut s);
    step(&mut m, |k| k.ok = true);
    for _ in 0..60 {
        frame(&m, &mut s);
    }
    step(&mut m, |k| k.ok = true);
    *crate::play::netplay::SAVED.lock().unwrap() = None;
    assert_eq!(m.screen, Screen::Lobby);
    for _ in 0..60 {
        frame(&m, &mut s);
    }
    assert_eq!(s.label(Page::of(&m)), Some("Continue"), "the lobby's title tab");
    assert_eq!(back_home(&mut m, &mut s), Some("Continue"), "the zoom back from the lobby");
    assert_eq!(m.main_rows()[m.sel], Row::Continue);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The lobby's own title tab, with no slide label (a --shot of it): the name of the Clubhouse tile that opened it
/// (Continue's for a saved match's lobby), its own words only with none.
#[test]
fn a_lobby_reads_its_tiles_name() {
    use super::super::title_bar::labelled;
    let mut m = Menu { screen: Screen::Lobby, ..Default::default() };
    super::super::online::sample(&mut m);
    m.seats[0] = Some(Dev::Keys);
    assert!(m.online());
    let own = labelled(None, || quads(&m));
    assert_eq!(own, labelled(Some("Online lobby"), || quads(&m)), "no tile: its own words");
    for (r, words) in [(Row::Continue, "Continue"), (Row::Local, "Match"), (Row::Tournament, "Tournament")] {
        m.club.came = Some(r);
        let own = labelled(None, || quads(&m));
        assert_eq!(own, labelled(Some(words), || quads(&m)), "{r:?}");
        assert_ne!(own, labelled(Some("Online lobby"), || quads(&m)), "{r:?}");
    }
}
