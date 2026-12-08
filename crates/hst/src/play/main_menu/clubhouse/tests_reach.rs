//! B1018: on home, ↑↓←→ from Match reach every row (each tile, the Online toggle, and the pills: Set your name,
//! Settings, Donate, Quit), whatever the view's shape, Menu Size and the tiles up.

use super::*;

/// The rows the arrows reach from Match on `m`'s home, walking every way from each row reached.
fn reached(m: &Menu) -> Vec<Row> {
    let rows = m.main_rows();
    let mut seen = vec![m.main_at(Row::Local)];
    let mut at = 0;
    while at < seen.len() {
        for k in [
            Press { up: true, ..Default::default() },
            Press { down: true, ..Default::default() },
            Press { left: true, ..Default::default() },
            Press { right: true, ..Default::default() },
        ] {
            let mut step = m.clone();
            step.sel = seen[at];
            assert!(step.club_step(Dev::Keys, k, &mut Vec::new()));
            if !seen.contains(&step.sel) {
                seen.push(step.sel);
            }
        }
        at += 1;
    }
    seen.iter().map(|&i| rows[i]).collect()
}

#[test]
fn arrows_reach_every_row_on_home() {
    for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 16.0 / 10.0, 5.0 / 4.0, 1.0, 3.0 / 4.0, 19.5 / 9.0, 9.0 / 16.0, 9.0 / 19.5] {
        for k in [0.8, 1.0, 1.13, 1.25, 1.3, 1.5, 1.75, 2.0] {
            // fresh, and after a match (its save a Continue tile)
            for saved in [false, true] {
                let base = if saved { super::super::continue_screen::tests::with_saves(2) } else { Menu::default() };
                // and with the Online toggle on (back home from an online match)
                for party in [Party::Solo, Party::Online] {
                    let mut m = Menu { screen: Screen::Main, grid: super::super::Grid::fit_at(aspect, k), ..base.clone() };
                    m.club.party = party;
                    let got = reached(&m);
                    for r in m.main_rows() {
                        assert!(got.contains(&r), "{aspect} at {k}, saved {saved}, {party:?}: {r:?} never reached ({got:?})");
                    }
                }
            }
        }
    }
}
