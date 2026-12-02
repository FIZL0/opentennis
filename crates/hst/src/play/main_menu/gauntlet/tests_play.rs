//! B832b: the Setup page's Play button: last in the focus order, Start presses it from anywhere on the page, a tap on
//! it too, at any aspect ratio.

use super::tests::ranks;
use super::*;
use crate::play::main_menu::pointer::{self, Act};

fn setup() -> Menu {
    set_ranks(&ranks());
    let mut m = Menu::default();
    m.gauntlet_open(&mut Vec::new());
    assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Setup));
    m.gauntlet.you = Some(Who::Disc(0));
    m
}

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut p = Press::default();
    f(&mut p);
    p
}

fn play_row(m: &Menu) -> usize {
    m.gauntlet_setup_rows().iter().position(|r| r.0 == SetupRow::Go).expect("a Play row")
}

/// ↓ from the top goes through every Setup row before Play, which is last (in from the strip below its cells, as the
/// lobby's Start under its strip), then wraps to the top.
#[test]
fn play_is_last_in_the_focus_order() {
    let mut m = setup();
    let go = play_row(&m);
    assert_eq!(go, m.gauntlet_setup_rows().len() - 1);
    m.sel = 0;
    let mut seen = vec![m.sel];
    for _ in 0..10 {
        m.step(Dev::Keys, press(|p| p.down = true));
        if m.sel == 0 {
            break;
        }
        seen.push(m.sel);
    }
    assert_eq!(seen.last(), Some(&go), "{seen:?}");
    assert!(seen[..seen.len() - 1].iter().all(|&s| s < go), "{seen:?}");
    // ↑ from the top wraps to Play
    m.sel = 0;
    m.step(Dev::Keys, press(|p| p.up = true));
    assert_eq!(m.sel, go);
}

/// A pad's Start (✕ and Start at once), or Start alone, on any Setup row is Play: the player pick, nothing on the row changed.
#[test]
fn start_presses_play_from_any_row() {
    let n = setup().gauntlet_setup_rows().len();
    for sel in 0..n {
        let mut m = setup();
        m.sel = sel;
        let (doubles, start, rules) = (m.gauntlet.doubles, m.gauntlet.start, m.gauntlet.rules.clone());
        m.step(Dev::Keys, press(|p| (p.ok, p.name) = (true, true)));
        assert_eq!(m.screen, Screen::Chars, "row {sel}");
        assert_eq!((m.gauntlet.doubles, m.gauntlet.start, m.gauntlet.rules == rules), (doubles, start, true), "row {sel}");
        // Start alone (the keyboard's N) too
        let mut m = setup();
        m.sel = sel;
        m.step(Dev::Keys, press(|p| p.name = true));
        assert_eq!(m.screen, Screen::Chars, "row {sel}, Start alone");
    }
}

/// Play is drawn and tappable on every window shape, inside the view; a tap on it opens the player pick.
#[test]
fn play_is_tappable_at_any_aspect() {
    for a in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 9.0 / 16.0, 0.5] {
        let mut m = setup();
        m.grid = super::super::Grid::fit(a);
        let go = play_row(&m);
        let (hits, _) = pointer::tests::hits(&m);
        let h = hits.iter().find(|h| h.act == Act::Row(go, pointer::OK)).unwrap_or_else(|| panic!("{a}: no Play"));
        let v = m.grid.view;
        assert!(h.rect[0] >= v[0] - 0.5 && h.rect[0] + h.rect[2] <= v[2] + 0.5 && h.rect[1] >= v[1] - 0.5 && h.rect[1] + h.rect[3] <= v[3] + 0.5, "{a}: {:?} in {v:?}", h.rect);
        for o in hits.iter().filter(|o| matches!(o.act, Act::Row(i, _) if i != go)) {
            let r = o.rect;
            let apart = r[0] + r[2] <= h.rect[0] || h.rect[0] + h.rect[2] <= r[0] || r[1] + r[3] <= h.rect[1] || h.rect[1] + h.rect[3] <= r[1];
            assert!(apart, "{a}: Play {:?} over {:?} {r:?}", h.rect, o.act);
        }
        m.point(Dev::Keys, h.act, true);
        assert_eq!(m.screen, Screen::Chars, "{a}");
    }
}
