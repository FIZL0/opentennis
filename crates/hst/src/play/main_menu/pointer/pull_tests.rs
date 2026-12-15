//! B1091: a finger's drag on a menu list moves the list pixel for pixel, its own scroll position, while the highlight
//! stays on its row; the arrows still move the highlight and keep it in view.

use std::time::Duration;

use bevy::input::touch::{TouchInput, TouchPhase};

use super::super::{Dev, Effect, Grid, Menu, Screen};
use super::*;

const FRAME: Duration = Duration::from_millis(16);
/// The window (px) and Menu Size: big, so the Settings pages scroll.
const W: f32 = 800.0;
const H: f32 = 448.0;
const K: f32 = 1.25;

/// The `pointer` system on a W×H window at Menu Size `K` showing `m`'s screen.
fn app(m: &Menu) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(FRAME));
    app.init_resource::<Pending>().insert_resource(PinnedView(K)).add_systems(Update, pointer);
    let win = app.world_mut().spawn((Window { resolution: (W as u32, H as u32).into(), ..default() }, PrimaryWindow)).id();
    app.insert_resource(Hits(super::tests::hits(m).0, None));
    app.update();
    (app, win)
}

/// One frame with finger 7's `phase` at (x, y) (none: no touch event), its acts played on `m` (only sounds back).
fn frame(app: &mut App, win: Entity, m: &mut Menu, ev: Option<(TouchPhase, f32, f32)>) -> Vec<(Act, bool)> {
    if let Some((phase, x, y)) = ev {
        app.world_mut().write_message(TouchInput { phase, position: Vec2::new(x, y), window: win, force: None, id: 7 });
    }
    app.update();
    let acts = std::mem::take(&mut app.world_mut().resource_mut::<Pending>().0);
    for &(a, tap) in &acts {
        for fx in m.point(Dev::Keys, a, tap) {
            assert!(matches!(fx, Effect::Sound(_)), "{fx:?}");
        }
    }
    acts
}

/// Row `i`'s rect as `m` draws it now (none: off view).
fn row(m: &Menu, i: usize) -> Option<[f32; 4]> {
    super::tests::hits(m).0.into_iter().find(|h| matches!(h.act, Act::Row(r, _) if r == i)).map(|h| h.rect)
}

/// A 640×448 menu point in window px (the view is the whole window at Menu Size `K`).
fn px(x: f32, y: f32) -> (f32, f32) {
    let (share, vshare) = widescreen::menu_shares(W / H, K);
    ((x * share / 6.4 + 50.0 * (1.0 - share)) / 100.0 * W, (y * vshare / 4.48 + 50.0 * (1.0 - vshare)) / 100.0 * H)
}

/// How far (menu units) `d` window px down is on this view.
fn units(d: f32) -> f32 {
    d / H * 448.0 / widescreen::menu_shares(W / H, K).1
}

/// The Graphics page, scrolling at this size.
fn graphics() -> Menu {
    let m = Menu { screen: Screen::Graphics, grid: Grid::fit_at(W / H, K), ..default() };
    let n = super::super::options::page(m.screen).len();
    let on: Vec<usize> = (0..n).filter(|&i| row(&m, i).is_some()).collect();
    assert!(row(&m, n - 1).is_none() && on.len() >= 3, "the page scrolls: its last row off view {on:?}");
    m
}

/// A finger up the Graphics page moves its rows up with it pixel for pixel (not a whole row at a time), the chosen row
/// staying chosen; let go, the list stays where the finger left it.
#[test]
fn a_drag_moves_the_rows_pixel_for_pixel() {
    let mut m = graphics();
    let (mut app, win) = app(&m);
    let r2 = row(&m, 1).unwrap();
    let (x, y) = px(r2[0] + r2[2] / 2.0, r2[1] + r2[3] / 2.0);
    frame(&mut app, win, &mut m, Some((TouchPhase::Started, x, y)));
    for i in 1..=5 {
        frame(&mut app, win, &mut m, Some((TouchPhase::Moved, x, y - 5.0 * i as f32)));
    }
    assert_eq!(m.sel, 0, "the highlight stays on its row");
    let now = row(&m, 1).expect("row 1 still on view");
    let gone = r2[1] - now[1];
    let want = units(25.0 - fling::SLOP_DRAG);
    assert!((gone - want).abs() < 0.5, "row 1 moved up {gone}, the finger {want}");
    // held still, let go: no flick, the list stays put
    for _ in 0..10 {
        frame(&mut app, win, &mut m, Some((TouchPhase::Moved, x, y - 25.0)));
    }
    frame(&mut app, win, &mut m, Some((TouchPhase::Ended, x, y - 25.0)));
    for _ in 0..5 {
        frame(&mut app, win, &mut m, None);
    }
    assert_eq!(m.sel, 0);
    assert!((row(&m, 1).unwrap()[1] - now[1]).abs() < 0.01, "stays where the finger left it");
}

/// Dragged far down the page, the chosen first row is off view; ↓ then moves the highlight to row 1 and brings it
/// back into view.
#[test]
fn the_arrows_keep_the_highlight_in_view() {
    let mut m = graphics();
    let (mut app, win) = app(&m);
    let n = super::super::options::page(m.screen).len();
    let r2 = row(&m, 1).unwrap();
    let (x, y) = px(r2[0] + r2[2] / 2.0, r2[1] + r2[3] / 2.0);
    frame(&mut app, win, &mut m, Some((TouchPhase::Started, x, y)));
    for i in 1..=20 {
        frame(&mut app, win, &mut m, Some((TouchPhase::Moved, x, y - 12.0 * i as f32)));
    }
    for _ in 0..10 {
        frame(&mut app, win, &mut m, Some((TouchPhase::Moved, x, y - 240.0)));
    }
    frame(&mut app, win, &mut m, Some((TouchPhase::Ended, x, y - 240.0)));
    assert_eq!(m.sel, 0);
    assert!(row(&m, 0).is_none() && row(&m, n - 1).is_some(), "dragged to the foot, held there");
    m.step(Dev::Keys, press_down());
    assert_eq!(m.sel, 1);
    assert!(row(&m, 1).is_some(), "the highlight back in view");
}

fn press_down() -> super::super::Press {
    super::super::Press { down: true, ..Default::default() }
}

/// The home list (twenty rows 30 high, five on view): a finger's pull moves it pixel for pixel and leaves it there,
/// the chosen row unmoved; ↓ past the rows on view moves it just enough to show the chosen row; a pull starting off
/// the list leaves it be.
#[test]
fn the_home_list_follows_the_finger() {
    let t = super::tests::text_with_mods(0);
    let mut d = super::super::Draw { out: Vec::new(), text: &t, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    let hs = [30.0; 20];
    let (top, room, bar) = (100.0, 150.0, 400.0);
    let tops = |d: &mut super::super::Draw, sel: usize| super::super::home::scrolled_on(d, Some(Screen::Main), &hs, sel, top, room, bar);
    assert_eq!(tops(&mut d, 0)[0], Some(100.0), "at its top");
    // a finger down on the list's middle (a 4:3 view at Menu Size 1: 640×448 units are its fractions)
    let at = Vec2::new(300.0 / 640.0, 170.0 / 448.0);
    // (as `Menu::point` keeps it with the Clubhouse off)
    let pull = |moved: f32| pull::pulled(Screen::Main, pull::Pull { drag: 7_000_001, p: at, aspect: 4.0 / 3.0, k: 1.0, moved, rows: 0, across: false });
    pull(-17.0);
    let now = tops(&mut d, 0);
    assert_eq!(now[0], None, "row 0 half gone: hidden");
    assert_eq!(now[1], Some(100.0 + 30.0 - 17.0), "row 1 up 17 with the finger");
    pull(-95.0);
    let now = tops(&mut d, 0);
    assert_eq!(now[4], Some(100.0 + 120.0 - 95.0));
    // let go (no more pulls): it stays
    assert_eq!(tops(&mut d, 0)[4], Some(100.0 + 120.0 - 95.0));
    // the cursor moves to row 1, off view above: the list moves just enough to show it
    assert_eq!(tops(&mut d, 1)[1], Some(100.0));
    // pulled far past the foot: held at the last row
    pull(-2000.0);
    assert_eq!(tops(&mut d, 1)[19], Some(100.0 + room - 30.0));
    // a new drag below the list moves nothing
    let off = Vec2::new(300.0 / 640.0, 420.0 / 448.0);
    pull::pulled(Screen::Main, pull::Pull { drag: 7_000_002, p: off, aspect: 4.0 / 3.0, k: 1.0, moved: 60.0, rows: 0, across: false });
    assert_eq!(tops(&mut d, 1)[19], Some(100.0 + room - 30.0));
}

/// On a screen with no list drawn that keeps a scroll position (B1113: Controls before its table is drawn) a pull still steps the cursor a
/// row for each whole row the finger goes; on a Settings page it moves the list, not the cursor.
#[test]
fn other_lists_still_step() {
    let pull = |rows: i32| Act::Pull(pull::Pull { drag: 7_000_003, p: Vec2::splat(0.5), aspect: 4.0 / 3.0, k: 1.0, moved: -40.0, rows, across: false });
    let mut m = Menu { screen: Screen::Graphics, ..default() };
    m.point(Dev::Keys, pull(2), true);
    assert_eq!(m.sel, 0, "Settings: the list moves, not the cursor");
    let mut m = Menu { screen: Screen::Controls, ..default() };
    assert!(!pull::own_scroll(m.screen));
    m.point(Dev::Keys, pull(2), true);
    assert_eq!(m.sel, 2, "Controls: two rows down");
}

/// Left alone a moment (its screen left and come back to), a list a finger moved is the cursor's again: the old drag
/// doesn't come back.
#[test]
fn a_left_list_forgets_the_drag() {
    let t = super::tests::text_with_mods(0);
    let mut d = super::super::Draw { out: Vec::new(), text: &t, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    let hs = [30.0; 20];
    let tops = |d: &mut super::super::Draw| super::super::home::scrolled_on(d, Some(Screen::Main), &hs, 0, 100.0, 150.0, 400.0);
    tops(&mut d);
    pull::pulled(Screen::Main, pull::Pull { drag: 7_000_004, p: Vec2::new(300.0 / 640.0, 170.0 / 448.0), aspect: 4.0 / 3.0, k: 1.0, moved: -60.0, rows: 0, across: false });
    assert_eq!(tops(&mut d)[2], Some(100.0), "pulled up two rows");
    std::thread::sleep(Duration::from_millis(600));
    assert_eq!(tops(&mut d)[0], Some(100.0), "back at the cursor's place");
}
