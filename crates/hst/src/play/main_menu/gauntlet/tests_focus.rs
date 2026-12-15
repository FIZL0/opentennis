//! B858, F111: the local Setup page's d-pad focus: ↑↓ walk the card's rows and Start run (round from the last to the
//! first), ←→ change the row's value and never move the focus; the rows and Start run sit inside the card and the
//! view at any width.

use super::tests_mods::menu_with_mods;
use super::*;

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut p = Press::default();
    f(&mut p);
    p
}

/// The Setup page (Mod opponents too: a mod character installed) on a view of aspect `a`.
fn setup(a: f32) -> Menu {
    let mut m = menu_with_mods();
    m.grid = super::super::Grid::fit(a);
    m.gauntlet_open(&mut Vec::new());
    assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Setup));
    m
}

#[test]
fn the_dpad_walks_every_row_and_start_run() {
    for a in [16.0 / 9.0, 9.0 / 16.0, 4.0 / 3.0] {
        let mut m = setup(a);
        let rows = m.gauntlet_setup_rows();
        assert_eq!(rows.iter().map(|r| r.0).collect::<Vec<_>>(), [SetupRow::Start, SetupRow::Sets, SetupRow::Games, SetupRow::Rules, SetupRow::Mods, SetupRow::Go]);
        m.sel = 0;
        for i in 1..=rows.len() {
            m.step(Dev::Keys, press(|p| p.down = true));
            assert_eq!(m.sel, i % rows.len(), "{a}: ↓ to the next row, round to the first");
        }
        m.step(Dev::Keys, press(|p| p.up = true));
        assert_eq!(m.sel, rows.len() - 1, "{a}: ↑ from the first: Start run");
        // ←→ change a value where the focus is
        for (i, row) in rows.iter().enumerate().filter(|r| !matches!(r.1.0, SetupRow::Rules | SetupRow::Go)) {
            m.sel = i;
            let before = (m.gauntlet.start, m.gauntlet.games, m.gauntlet.rules.sets, m.gauntlet.rules.mods);
            m.step(Dev::Keys, press(|p| p.right = true));
            assert_eq!(m.sel, i, "{a}: → keeps the focus on {:?}", row.0);
            assert_ne!((m.gauntlet.start, m.gauntlet.games, m.gauntlet.rules.sets, m.gauntlet.rules.mods), before, "{a}: → changes {:?}", row.0);
            m.step(Dev::Keys, press(|p| p.left = true));
            assert_eq!((m.gauntlet.start, m.gauntlet.games, m.gauntlet.rules.sets, m.gauntlet.rules.mods), before, "{a}: ← changes {:?} back", row.0);
        }
        // ✕ on Offbeat Rules opens its box
        m.sel = rows.iter().position(|r| r.0 == SetupRow::Rules).unwrap();
        m.step(Dev::Keys, press(|p| p.ok = true));
        assert_eq!(m.rules, Some(0), "{a}");
    }
}

#[test]
fn the_card_holds_its_rows_on_every_shape() {
    for a in [16.0 / 9.0, 9.0 / 16.0, 4.0 / 3.0, 21.0 / 9.0] {
        let m = setup(a);
        let l = m.gauntlet_ladder();
        let geo = page::page_geo(draw::page_area(&m, &l), true);
        let [cx, cy, cw, ch] = geo.card;
        let [l0, t0, r0, b0] = m.grid.view;
        let n = m.gauntlet_setup_rows().len() - 1;
        let inside = |[x, y, w, h]: [f32; 4], [ox, oy, ow, oh]: [f32; 4]| x >= ox - 0.5 && y >= oy - 0.5 && x + w <= ox + ow + 0.5 && y + h <= oy + oh + 0.5;
        for r in page::setup_rows(geo.card, n) {
            assert!(inside(r, geo.card) && r[3] >= 24.0, "{a}: row {r:?} in the card {:?}", geo.card);
        }
        let view = [l0, t0, r0 - l0, b0 - t0];
        assert!(inside(geo.buttons, view) && inside(geo.card, view), "{a}: {:?} {:?} in the view {view:?}", geo.card, geo.buttons);
        assert!(geo.buttons[1] >= cy + ch && cw > 0.0 && cx >= l0, "{a}");
        for t in geo.tabs.expect("tabs") {
            assert!(inside(t, view) && t[1] + t[3] <= cy, "{a}: tab {t:?} over the card");
        }
    }
}
