//! B1112: the Mods pages' grids keep a scroll position of their own: a finger's drag moves the tiles pixel for pixel
//! while the highlight stays on its tile; the arrows still move the highlight and keep it in view.

use super::super::Dev;
use super::super::pointer::{Act, pull::Pull, tests::hits};
use super::tests::{DRAWN, a_mod};
use super::*;

/// A Mods page's grid long enough to scroll (Upload, 40 installed mods), the cursor on its first tile.
fn long_grid() -> Menu {
    let mut m = Menu { screen: Screen::Mods, ..default() };
    m.add.list = (0..40).map(|i| a_mod(&format!("m{i}"), &format!("M{i}"))).collect();
    m.mods_page(Page::Upload, 0);
    m.sel = m.add.acts();
    m
}

/// Tile `i`'s rect as `m` draws it now (none: off view).
fn tile(m: &Menu, i: usize) -> Option<[f32; 4]> {
    let t = m.add.acts() + i;
    hits(m).0.into_iter().find(|h| h.act == Act::Tile(t)).map(|h| h.rect)
}

/// The finger's pull on the grid: drag `drag`, gone `moved` (menu units, up negative) and `rows` whole rows.
fn pull(m: &mut Menu, drag: u64, moved: f32, rows: i32) {
    let g = grid::lay_of(m).grid;
    let p = Vec2::new((g[0] + g[2] / 2.0) / 640.0, (g[1] + g[3] / 2.0) / 448.0);
    m.point(Dev::Keys, Act::Pull(Pull { drag, p, aspect: 4.0 / 3.0, k: 1.0, moved, rows, across: false }), true);
}

#[test]
fn a_drag_moves_the_tiles_pixel_for_pixel() {
    let _one = DRAWN.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = long_grid();
    let cols = grid::lay_of(&m).cols;
    let sel = m.sel;
    let i = cols * 2;
    let r0 = tile(&m, i).expect("the third row on view");
    // the finger goes up 13.5: the tiles go up with it, the highlight stays
    pull(&mut m, 8_100_001, -13.5, 0);
    let r1 = tile(&m, i).expect("still on view");
    assert!((r0[1] - 13.5 - r1[1]).abs() < 1e-3, "{r0:?} → {r1:?}");
    assert_eq!(m.sel, sel);
    // a long drag (whole rows) moves the grid, not the cursor
    let th = grid::lay_of(&m).tile[1];
    pull(&mut m, 8_100_001, -(th * 2.5), -2);
    assert_eq!(m.sel, sel, "the cursor stayed on its tile");
    let r2 = tile(&m, cols * 4).expect("a lower row on view");
    // let go: the grid stays where the finger left it, and a tap lands on the moved tile
    let again = tile(&m, cols * 4).unwrap();
    assert_eq!(again, r2);
    assert_eq!(super::super::pointer::tests::act_at(&m, r2[0] + 10.0, r2[1] + 10.0), Some(Act::Tile(m.add.acts() + cols * 4)));
}

#[test]
fn the_arrows_keep_the_highlight_in_view() {
    let _one = DRAWN.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = long_grid();
    let l = grid::lay_of(&m);
    let g = l.grid;
    // dragged far down the list: the first tile (the cursor's) is off view above
    pull(&mut m, 8_100_002, -(l.tile[1] * 4.0), 0);
    assert!(tile(&m, 0).is_none(), "the first row scrolled off");
    // ↓ moves the cursor a row; the grid moves just enough to show it
    m.mods_step(Press { down: true, ..default() }, &mut Vec::new());
    let i = m.sel - m.add.acts();
    let r = tile(&m, i).expect("the cursor's tile in view");
    assert!(r[1] >= g[1] - 1e-3 && r[1] + r[3] <= g[1] + g[3] + 1e-3, "{r:?} in {g:?}");
    // pulled far past the end: held there, the last tile on view
    pull(&mut m, 8_100_003, -5000.0, 0);
    let last = m.add.list.len() - 1;
    let r = tile(&m, last).expect("the last tile on view");
    assert!(r[1] + r[3] <= g[1] + g[3] + 1e-3, "{r:?} in {g:?}");
    // and back to the top
    pull(&mut m, 8_100_004, 5000.0, 0);
    assert!(tile(&m, 0).is_some());
}

/// Another page (or kind tab, Show tab, filter, search) shows the grid from its top again: the finger's old place is gone.
#[test]
fn another_tab_starts_at_the_top() {
    let _one = DRAWN.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = long_grid();
    let th = grid::lay_of(&m).tile[1];
    pull(&mut m, 8_100_005, -(th * 4.0), 0);
    assert!(tile(&m, 0).is_none(), "the first row scrolled off");
    m.mods_page(Page::Installed, 0);
    m.add.relist();
    let l = grid::lay_of(&m);
    assert!(grid::lines(&m.add.secs(), l.cols).len() > l.fit(&grid::lines(&m.add.secs(), l.cols), 0) + 4, "Installed's grid is as long");
    assert!(tile(&m, 0).is_some(), "back at the top");
}

/// A row scrolled partly over the grid's top shows its lower part, cut at the grid's top, and takes taps only there;
/// once a finger moved the grid, the page's top line follows it (`follow`: the pictures fetched and the arrows' next
/// scroll go from there).
#[test]
fn a_row_slides_out_at_the_top_and_top_follows() {
    let _one = DRAWN.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = long_grid();
    let l = grid::lay_of(&m);
    let g = l.grid;
    let r0 = tile(&m, 0).expect("the first tile on view");
    // the first row (under its heading) pushed 10 over the grid's top
    let up = r0[1] - g[1] + 10.0;
    pull(&mut m, 8_100_006, -up, 0);
    let r = tile(&m, 0).expect("the first row's lower part");
    assert!((r[1] - g[1]).abs() < 1e-3 && (r[3] - (l.tile[1] - 10.0)).abs() < 1e-3, "{r:?} in {g:?}");
    // pushed further: the page's top is the first line showing whole
    pull(&mut m, 8_100_006, -(up + l.tile[1] * 2.0), 0);
    let _ = hits(&m);
    // (on this thread: the grid's last drawing is kept per test thread)
    let mut world = World::new();
    world.insert_resource(m);
    bevy::ecs::system::RunSystemOnce::run_system_once(&mut world, grid::pull::follow).unwrap();
    let m = world.resource::<Menu>();
    assert!(m.add.top > 1, "{}", m.add.top);
    assert!(m.add.b.down);
    let lines = grid::lines(&m.add.secs(), l.cols);
    let first = match lines[m.add.top] {
        grid::Line::Row(s, _) => s,
        grid::Line::Head(_) => panic!("a heading"),
    };
    let r = tile(m, first).expect("the top line's tiles on view");
    assert!(r[1] >= g[1] - 1e-3 && (r[3] - l.tile[1]).abs() < 1e-3, "{r:?} in {g:?}");
    // the row over it is cut at the grid's top, or gone
    if let Some(r) = tile(m, first - l.cols) {
        assert!(r[3] < l.tile[1] - 1e-3, "{r:?}");
    }
}
