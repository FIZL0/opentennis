//! B1018: on the Clubhouse home, ↑↓←→ reach every row from Match: the tiles, the Online toggle and the pills (the name
//! chip, Settings, Donate, Quit), whatever the window's shape and the Menu Size.

use super::*;

fn press(dir: usize) -> Press {
    let mut k = Press::default();
    match dir {
        0 => k.up = true,
        1 => k.down = true,
        2 => k.left = true,
        _ => k.right = true,
    }
    k
}

/// The rows ↑↓←→ reach from `from` on `m` (every move from every row reached).
fn reached(m: &mut Menu, from: usize) -> Vec<bool> {
    let n = m.main_rows().len();
    let mut seen = vec![false; n];
    let mut todo = vec![from];
    seen[from] = true;
    while let Some(at) = todo.pop() {
        for dir in 0..4 {
            m.sel = at;
            m.club_step(Dev::Keys, press(dir), &mut Vec::new());
            if !seen[m.sel] {
                seen[m.sel] = true;
                todo.push(m.sel);
            }
        }
    }
    seen
}

#[test]
fn the_cursor_reaches_every_row() {
    let mut fails = Vec::new();
    for aspect in [16.0 / 9.0, 21.0 / 9.0, 16.0 / 10.0, 4.0 / 3.0, 5.0 / 4.0, 1.0, 19.5 / 9.0, 9.0 / 16.0, 9.0 / 19.5] {
        for k in [0.75, 1.0, 1.25, 1.5, 1.75, 2.0] {
            let mut m = Menu { screen: Screen::Main, seats: [Some(Dev::Keys), None, None, None], p1: Some(Dev::Keys), ..Default::default() };
            m.grid = super::super::Grid::fit_at(aspect, k);
            let rows = m.main_rows();
            let local = m.main_at(Row::Local);
            let seen = reached(&mut m, local);
            let missed: Vec<Row> = rows.iter().zip(&seen).filter(|p| !p.1).map(|p| *p.0).collect();
            if !missed.is_empty() {
                let lay = lay(home_view(&m), &rows);
                fails.push(format!("aspect {aspect} Menu Size {k}: {missed:?} out of reach (toggle {:?}, pills {:?})", lay.toggle, lay.pills));
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}
