//! B1078: a finger's drag and flick on a menu list, through the `pointer` system: the list follows the finger a row per
//! row's height, a flick keeps going and eases out, a drag never selects or presses what it started on, a still tap does.

use std::time::Duration;

use bevy::input::touch::{TouchInput, TouchPhase};

use super::super::{Dev, Effect, Menu, Screen};
use super::*;

/// A frame's length in these tests.
const FRAME: Duration = Duration::from_millis(16);

/// An 800×448 window at Menu Size 1 (448 window px = 448 menu px) whose screen is `hits`, with a fixed frame time.
fn app(hits: Vec<Hit>) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(FRAME));
    app.init_resource::<Pending>().insert_resource(PinnedView(1.0)).add_systems(Update, pointer);
    let win = app.world_mut().spawn((Window { resolution: (800, 448).into(), ..default() }, PrimaryWindow)).id();
    app.insert_resource(Hits(hits, None));
    app.update();
    (app, win)
}

/// One frame with finger 7's `phase` at (x, y) (none: a frame with no touch event): what `pointer` sent.
fn frame(app: &mut App, win: Entity, ev: Option<(TouchPhase, f32, f32)>) -> Vec<(Act, bool)> {
    if let Some((phase, x, y)) = ev {
        app.world_mut().write_message(TouchInput { phase, position: Vec2::new(x, y), window: win, force: None, id: 7 });
    }
    app.update();
    std::mem::take(&mut app.world_mut().resource_mut::<Pending>().0)
}

/// Eight stacked rows 30 high from y 40, across the middle of the screen.
fn rows() -> Vec<Hit> {
    (0..8).map(|i| Hit { rect: [120.0, 40.0 + 30.0 * i as f32, 400.0, 30.0], anchor: Anchor::Centre, act: Act::Row(i, OK) }).collect()
}

/// A list's steps: `1` the cursor down a row, `-1` up, `2` / `-2` right / left (B1091: a pull's whole rows, for a list
/// with no scroll position of its own); none for anything else.
fn steps_of(a: &Act) -> Vec<i32> {
    let k = match a {
        Act::Drag(k) => k,
        Act::Pull(p) => return vec![p.rows.signum() * if p.across { 2 } else { 1 }; p.rows.unsigned_abs() as usize],
        _ => return Vec::new(),
    };
    [(k.down, 1), (k.up, -1), (k.right, 2), (k.left, -2)].into_iter().find(|s| s.0).map(|s| s.1).into_iter().collect()
}

/// The finger down at (400, y0), moved `dy` px a frame for `n` frames: everything sent on the way.
fn drag(app: &mut App, win: Entity, y0: f32, dy: f32, n: usize) -> Vec<(Act, bool)> {
    let mut out = frame(app, win, Some((TouchPhase::Started, 400.0, y0)));
    for i in 1..=n {
        out.extend(frame(app, win, Some((TouchPhase::Moved, 400.0, y0 + dy * i as f32))));
    }
    out
}

/// A still tap on a row selects and chooses it, nothing before the finger lifts.
#[test]
fn a_still_tap_selects() {
    let (mut app, win) = app(rows());
    assert_eq!(frame(&mut app, win, Some((TouchPhase::Started, 400.0, 205.0))), []);
    assert_eq!(frame(&mut app, win, Some((TouchPhase::Ended, 400.0, 205.0))), [(Act::Row(5, OK), true)]);
}

/// A drag that starts on row 5 never hovers, selects or presses it, nor any row it passes, and moves the cursor a row
/// for each row's height the finger goes (rows 30 high: 90 px up is three rows down), held still before letting go:
/// nothing more after.
#[test]
fn a_drag_follows_the_finger_and_never_selects() {
    let (mut app, win) = app(rows());
    let mut acts = drag(&mut app, win, 205.0, -10.0, 9);
    for _ in 0..10 {
        acts.extend(frame(&mut app, win, None));
    }
    acts.extend(frame(&mut app, win, Some((TouchPhase::Ended, 400.0, 115.0))));
    assert!(!acts.iter().any(|(a, _)| matches!(a, Act::Row(..))), "{acts:?}");
    let steps: Vec<i32> = acts.iter().flat_map(|(a, _)| steps_of(a)).collect();
    assert_eq!(steps, [1, 1, 1], "{acts:?}");
    for _ in 0..20 {
        assert_eq!(frame(&mut app, win, None), [], "no fling after a held drag");
    }
}

/// A flick (fast, let go while moving) keeps stepping after the finger lifts, farther apart as it slows, and stops.
#[test]
fn a_flick_keeps_going_and_eases_out() {
    let (mut app, win) = app(rows());
    let during = drag(&mut app, win, 280.0, -20.0, 6);
    assert_eq!(frame(&mut app, win, Some((TouchPhase::Ended, 400.0, 160.0))).iter().filter(|(a, _)| matches!(a, Act::Row(..))).count(), 0);
    let mut at = Vec::new();
    for f in 0..120 {
        for (a, _) in frame(&mut app, win, None) {
            assert!(matches!(a, Act::Pull(_)), "{a:?}");
            for s in steps_of(&a) {
                assert_eq!(s, 1, "{a:?}");
                at.push(f);
            }
        }
    }
    assert!(during.iter().flat_map(|(a, _)| steps_of(a)).count() >= 3, "{during:?}");
    assert!(at.len() >= 3, "the list keeps going: {at:?}");
    let gaps: Vec<i32> = at.windows(2).map(|w| w[1] - w[0]).collect();
    // (whole frames: a gap may come a frame shorter than the one before)
    assert!(gaps.windows(2).all(|g| g[1] + 1 >= g[0]) && gaps.last() > gaps.first(), "eases out: {at:?}");
    assert!(*at.last().unwrap() < 100, "and stops: {at:?}");
}

/// A finger down on a flicked list stops it, and that touch is no tap.
#[test]
fn a_touch_stops_a_flick() {
    let (mut app, win) = app(rows());
    drag(&mut app, win, 280.0, -20.0, 6);
    frame(&mut app, win, Some((TouchPhase::Ended, 400.0, 160.0)));
    frame(&mut app, win, None);
    assert_eq!(frame(&mut app, win, Some((TouchPhase::Started, 400.0, 205.0))), []);
    for _ in 0..5 {
        assert_eq!(frame(&mut app, win, None), []);
    }
    assert_eq!(frame(&mut app, win, Some((TouchPhase::Ended, 400.0, 205.0))), [], "the stopping touch chose nothing");
    assert_eq!(frame(&mut app, win, Some((TouchPhase::Started, 400.0, 205.0))), []);
    assert_eq!(frame(&mut app, win, Some((TouchPhase::Ended, 400.0, 205.0))), [(Act::Row(5, OK), true)], "the next tap does");
}

/// Sideways across stacked rows (Settings' rows, whose ← → change the value) neither steps nor taps.
#[test]
fn a_sideways_drag_on_a_list_changes_nothing() {
    let (mut app, win) = app(rows());
    let mut acts = frame(&mut app, win, Some((TouchPhase::Started, 300.0, 205.0)));
    for i in 1..=6 {
        acts.extend(frame(&mut app, win, Some((TouchPhase::Moved, 300.0 + 12.0 * i as f32, 205.0 + i as f32))));
    }
    acts.extend(frame(&mut app, win, Some((TouchPhase::Ended, 372.0, 211.0))));
    assert_eq!(acts, [], "{acts:?}");
}

/// The roster's column: a drag on its tiles scrolls the grid a line per line's height (tiles 50 apart), no tile picked.
#[test]
fn a_drag_scrolls_the_roster_column() {
    let mut hits = vec![Hit { rect: [100.0, 40.0, 440.0, 400.0], anchor: Anchor::Centre, act: Act::Grid(0) }];
    for i in 0..24 {
        let (c, r) = (i % 4, i / 4);
        hits.push(Hit { rect: [110.0 + 100.0 * c as f32, 50.0 + 50.0 * r as f32, 90.0, 46.0], anchor: Anchor::Centre, act: Act::Cell(0, i) });
    }
    let (mut app, win) = app(hits);
    let mut acts = drag(&mut app, win, 300.0, -10.0, 10);
    for _ in 0..10 {
        acts.extend(frame(&mut app, win, None));
    }
    acts.extend(frame(&mut app, win, Some((TouchPhase::Ended, 400.0, 200.0))));
    let scrolled: i32 = acts.iter().map(|(a, _)| if let Act::Scroll(0, d) = a { *d } else { 0 }).sum();
    assert_eq!(scrolled, 2, "{acts:?}");
    assert!(acts.iter().all(|(a, _)| matches!(a, Act::Scroll(0, _))), "{acts:?}");
}

/// The real Settings page: a drag down at its first row holds the list at its top (no wrap round to its last row); a
/// drag up neither moves the cursor (B1091: the list scrolls under it) nor changes any setting, and lets go with no tap.
#[test]
fn settings_drag_holds_at_the_ends() {
    let mut m = Menu { screen: Screen::Display, grid: super::super::Grid::fit(800.0 / 448.0), ..default() };
    let settings = m.settings;
    let (hs, _) = super::tests::hits(&m);
    let rows: Vec<[f32; 4]> = hs.iter().filter(|h| matches!(h.act, Act::Row(..))).map(|h| h.rect).collect();
    assert!(rows.len() >= 3, "{hs:?}");
    let (mut app, win) = app(hs);
    // a 640×448 point in window px (the view is the whole 800×448 window at Menu Size 1)
    let (share, vshare) = widescreen::menu_shares(800.0 / 448.0, 1.0);
    let px = |x: f32, y: f32| ((x * share / 6.4 + 50.0 * (1.0 - share)) * 8.0, (y * vshare / 4.48 + 50.0 * (1.0 - vshare)) * 4.48);
    let r = rows[1];
    let (x, y) = px(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
    let play = |app: &mut App, m: &mut Menu, ev| {
        let acts = frame(app, win, ev);
        for &(a, tap) in &acts {
            for fx in m.point(Dev::Keys, a, tap) {
                assert!(matches!(fx, Effect::Sound(_)), "{fx:?}");
            }
        }
        acts
    };
    play(&mut app, &mut m, Some((TouchPhase::Started, x, y)));
    for i in 1..=12 {
        play(&mut app, &mut m, Some((TouchPhase::Moved, x, y + 10.0 * i as f32)));
    }
    for _ in 0..10 {
        play(&mut app, &mut m, None);
    }
    play(&mut app, &mut m, Some((TouchPhase::Ended, x, y + 120.0)));
    assert_eq!((m.screen, m.sel, m.editing.is_some()), (Screen::Display, 0, false), "held at the top");
    play(&mut app, &mut m, Some((TouchPhase::Started, x, y + 100.0)));
    for i in 1..=8 {
        play(&mut app, &mut m, Some((TouchPhase::Moved, x, y + 100.0 - 10.0 * i as f32)));
    }
    for _ in 0..10 {
        play(&mut app, &mut m, None);
    }
    let up = play(&mut app, &mut m, Some((TouchPhase::Ended, x, y + 20.0)));
    assert_eq!(up, []);
    assert!(m.sel == 0 && m.screen == Screen::Display && m.editing.is_none(), "{}", m.sel);
    assert!(m.settings == settings, "no setting changed");
}

/// A mod character `i` (from game "Golf"), so the roster's grid runs past the view.
fn a_mod(i: usize) -> crate::mods::Mod {
    crate::mods::Mod {
        dir: format!("mods/m{i}").into(),
        id: format!("m{i}"),
        name: format!("M{i}"),
        source: "Golf".into(),
        costumes: vec!["model/c00.glb".into()],
        donor: i % 14,
        hand: 1.0,
        base: i % 14,
        overrides: vec![],
        ai_row: i % 14,
        texture_face: false,
        no_face: false,
        voice: "voice/".into(),
        motions: None,
        costume_of: None,
        skeleton: None,
        emotes: None,
        voice_takes: None,
        upscale: true,
        build: Default::default(),
    }
}

/// The real roster (1P, 40 mod characters: its grid runs past the view): a drag up on 1P's tiles scrolls the grid
/// down without picking or moving to a face, a drag back down scrolls it back and holds at its top.
#[test]
fn roster_drag_scrolls_without_picking() {
    let (w, h) = (640u32, 448u32);
    let a = w as f32 / h as f32;
    let mods = (0..40).map(a_mod).collect();
    let mut m = Menu { screen: Screen::Chars, mods, seats: [Some(Dev::Keys), None, None, None], grid: super::super::Grid::fit(a), ..default() };
    m.players[0] = super::super::Player::fresh();
    let (hs, _) = super::tests::hits(&m);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(FRAME));
    app.init_resource::<Pending>().insert_resource(PinnedView(1.0)).add_systems(Update, pointer);
    let win = app.world_mut().spawn((Window { resolution: (w, h).into(), ..default() }, PrimaryWindow)).id();
    app.insert_resource(Hits(hs, None));
    app.update();
    let (share, vshare) = widescreen::menu_shares(a, 1.0);
    let px = |x: f32, y: f32| ((x * share / 6.4 + 50.0 * (1.0 - share)) / 100.0 * w as f32, (y * vshare / 4.48 + 50.0 * (1.0 - vshare)) / 100.0 * h as f32);
    let [tx, ty, tw, th] = m.tile_rect(0, 6).expect("a tile on view");
    let (x, y) = px(tx + tw / 2.0, ty + th / 2.0);
    let cursor = m.players[0].cursor;
    let mut play = |m: &mut Menu, ev: Option<(TouchPhase, f32, f32)>| {
        let acts = frame(&mut app, win, ev);
        for &(act, tap) in &acts {
            assert!(matches!(act, Act::Scroll(0, _)), "{act:?}");
            m.point(Dev::Keys, act, tap);
        }
    };
    play(&mut m, Some((TouchPhase::Started, x, y)));
    for i in 1..=10 {
        play(&mut m, Some((TouchPhase::Moved, x, y - 15.0 * i as f32)));
    }
    for _ in 0..10 {
        play(&mut m, None);
    }
    play(&mut m, Some((TouchPhase::Ended, x, y - 150.0)));
    assert!(m.scroll[0] > 0, "scrolled down");
    assert_eq!((m.players[0].cursor, m.players[0].ready, m.screen), (cursor, false, Screen::Chars), "nothing picked");
    // from the tile again, on the grid whatever the height of the card's top
    play(&mut m, Some((TouchPhase::Started, x, y)));
    for i in 1..=20 {
        play(&mut m, Some((TouchPhase::Moved, x, y + 15.0 * i as f32)));
    }
    for _ in 0..10 {
        play(&mut m, None);
    }
    play(&mut m, Some((TouchPhase::Ended, x, y + 300.0)));
    assert_eq!((m.scroll[0], m.players[0].ready), (0, false), "back at the top");
}

/// B1181: a quick flick whose finger goes down and lifts in the same frame, 60 px up from row 5, scrolls the list
/// (two rows down) and presses nothing.
#[test]
fn a_flick_inside_one_frame_scrolls_and_presses_nothing() {
    let (mut app, win) = app(rows());
    for (phase, y) in [(TouchPhase::Started, 205.0), (TouchPhase::Ended, 145.0)] {
        app.world_mut().write_message(TouchInput { phase, position: Vec2::new(400.0, y), window: win, force: None, id: 7 });
    }
    let mut acts = frame(&mut app, win, None);
    for _ in 0..60 {
        acts.extend(frame(&mut app, win, None));
    }
    assert!(!acts.iter().any(|(a, _)| matches!(a, Act::Row(..))), "{acts:?}");
    let steps: Vec<i32> = acts.iter().flat_map(|(a, _)| steps_of(a)).collect();
    assert!(!steps.is_empty() && steps.iter().all(|&s| s == 1), "{acts:?}");
}

/// B1181: a flick no frame saw move while the finger was down (down one frame, lifted 60 px up the next) scrolls
/// and presses nothing.
#[test]
fn a_flick_seen_only_at_the_lift_scrolls_and_presses_nothing() {
    let (mut app, win) = app(rows());
    let mut acts = frame(&mut app, win, Some((TouchPhase::Started, 400.0, 205.0)));
    acts.extend(frame(&mut app, win, Some((TouchPhase::Ended, 400.0, 145.0))));
    for _ in 0..60 {
        acts.extend(frame(&mut app, win, None));
    }
    assert!(!acts.iter().any(|(a, _)| matches!(a, Act::Row(..))), "{acts:?}");
    let steps: Vec<i32> = acts.iter().flat_map(|(a, _)| steps_of(a)).collect();
    assert!(!steps.is_empty() && steps.iter().all(|&s| s == 1), "{acts:?}");
}
