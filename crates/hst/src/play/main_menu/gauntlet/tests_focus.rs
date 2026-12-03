//! B858: the local Setup page's d-pad focus follows the page as drawn: from the strip's first cell, ←→↑↓ reach every
//! cell and Play, and every one of them can be left and come back from, on one strip line (wide) and on two (narrow).

use super::tests_mods::menu_with_mods;
use super::*;

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut p = Press::default();
    f(&mut p);
    p
}

const PADS: [fn(&mut Press); 4] = [|p| p.up = true, |p| p.down = true, |p| p.left = true, |p| p.right = true];

/// The Setup page (Mod opponents too: a mod character installed) on a view of aspect `a`.
fn setup(a: f32) -> Menu {
    let mut m = menu_with_mods();
    m.grid = super::super::Grid::fit(a);
    m.gauntlet_open(&mut Vec::new());
    assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Setup));
    m
}

/// The rows a d-pad press takes the focus to from `from` (←→ on Format and Start rank change them, so only ↑↓ there).
fn moves(a: f32, from: usize) -> Vec<usize> {
    let rows = setup(a).gauntlet_setup_rows();
    let listed = !rows[from].0.in_strip() && rows[from].0 != SetupRow::Go;
    PADS.iter()
        .take(if listed { 2 } else { 4 })
        .map(|&f| {
            let mut m = setup(a);
            m.sel = from;
            m.step(Dev::Keys, press(f));
            assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Setup), "a press moves, nothing else");
            m.sel
        })
        .collect()
}

/// Every row reachable from `from` by d-pad presses.
fn reach(a: f32, from: usize) -> std::collections::BTreeSet<usize> {
    let (mut seen, mut todo) = (std::collections::BTreeSet::from([from]), vec![from]);
    while let Some(i) = todo.pop() {
        for j in moves(a, i) {
            if seen.insert(j) {
                todo.push(j);
            }
        }
    }
    seen
}

#[test]
fn the_dpad_reaches_every_strip_cell_and_play_at_any_width() {
    for (a, lines) in [(16.0 / 9.0, Some(1)), (9.0 / 16.0, Some(2)), (4.0 / 3.0, None)] {
        let m = setup(a);
        let rows = m.gauntlet_setup_rows();
        assert_eq!(rows.iter().filter(|r| r.0.in_strip()).count(), 4, "Sets, Games, Offbeat Rules, Mod opponents");
        let geo = m.gauntlet_setup_geo();
        if let Some(n) = lines {
            assert_eq!(geo.panels.len(), n, "{a}: the strip's lines");
        }
        let first = rows.iter().position(|r| r.0 == SetupRow::Sets).expect("Sets");
        let all: std::collections::BTreeSet<usize> = (0..rows.len()).collect();
        assert_eq!(reach(a, first), all, "{a}: every row from Sets");
        for (i, row) in rows.iter().enumerate() {
            assert!(reach(a, i).contains(&first), "{a}: back to Sets from {:?}", row.0);
            assert!(moves(a, i).iter().any(|&j| j != i), "{a}: {:?} can be left", row.0);
        }
        // ↓ from Start rank enters the strip on its first cell; ←→ keep to a line as drawn
        let start = rows.iter().position(|r| r.0 == SetupRow::Start).expect("Start rank");
        assert_eq!(moves(a, start)[1], first, "{a}");
        for i in (0..rows.len()).filter(|&i| rows[i].0.in_strip()) {
            for &j in &moves(a, i)[2..] {
                assert!((geo.rects[j][1] - geo.rects[i][1]).abs() < 1.0, "{a}: ←→ from {:?} left its line", rows[i].0);
            }
        }
    }
}
