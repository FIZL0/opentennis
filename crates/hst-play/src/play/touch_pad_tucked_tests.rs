//! F135: the touch pad put away on the menus with no match on: nothing drawn, every finger the menu's.

use std::sync::atomic::Ordering;

use bevy::ecs::system::RunSystemOnce;
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::tests::HELD;
use super::{EDITING, FRONT, Layout, Tapped, editing, input, menu_form, tucked};

const SIZE: Vec2 = Vec2::new(852.0, 393.0);

/// No match on: put away; Edit Touch Layout (opened from Settings) shows it all the same.
#[test]
fn put_away_with_no_match_shown_while_editing() {
    let _held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    let mut w = World::new();
    w.run_system_once(menu_form).unwrap();
    assert!(tucked(), "the menus with no match on put the pad away");
    EDITING.store(true, Ordering::Relaxed);
    assert!(editing() && !tucked(), "Edit Touch Layout shows the pad on the menus");
    EDITING.store(false, Ordering::Relaxed);
    FRONT.store(false, Ordering::Relaxed);
    assert!(!tucked(), "a match keeps it");
}

/// Put away, a tap where ✕ would be presses nothing and reaches the menu; with a match on the same tap is ✕'s.
#[test]
fn put_away_every_finger_is_the_menus() {
    let _held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    hst_base::seats::hold_touch(false);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, bevy::window::WindowPlugin::default()));
    app.insert_resource(super::super::controls::Bindings::default());
    input(&mut app);
    app.insert_resource(Tapped(true));
    let win = app.world_mut().query_filtered::<Entity, With<PrimaryWindow>>().single(app.world()).unwrap();
    app.world_mut().query::<&mut Window>().single_mut(app.world_mut()).unwrap().resolution.set(SIZE.x, SIZE.y);
    app.update();
    app.update();
    let touch = |app: &mut App, phase, p: Vec2, id| {
        app.world_mut().write_message(TouchInput { phase, position: p, window: win, force: None, id });
    };
    let cross = |app: &mut App| app.world_mut().query::<&Gamepad>().iter(app.world()).any(|g| g.pressed(GamepadButton::South));
    let stick = |app: &mut App| app.world_mut().query::<&Gamepad>().iter(app.world()).map(|g| g.left_stick()).sum::<Vec2>();
    let l = Layout::new(SIZE, [0.0; 4]);
    FRONT.store(true, Ordering::Relaxed);
    touch(&mut app, TouchPhase::Started, l.keys[0].center(), 1);
    app.update();
    assert!(!cross(&mut app), "put away, ✕'s place is the menu's");
    assert!(app.world().resource::<Touches>().just_pressed(1), "the menu sees the tap");
    touch(&mut app, TouchPhase::Ended, l.keys[0].center(), 1);
    touch(&mut app, TouchPhase::Started, l.corner, 2);
    app.update();
    touch(&mut app, TouchPhase::Moved, l.corner + Vec2::new(l.reach(), 0.0), 2);
    app.update();
    assert_eq!(stick(&mut app), Vec2::ZERO, "no stick on the menus");
    touch(&mut app, TouchPhase::Ended, l.corner, 2);
    app.update();
    // a match on: the pad is back
    FRONT.store(false, Ordering::Relaxed);
    touch(&mut app, TouchPhase::Started, l.keys[0].center(), 3);
    app.update();
    assert!(cross(&mut app), "a match's ✕");
    assert!(!app.world().resource::<Touches>().any_just_pressed());
    touch(&mut app, TouchPhase::Ended, l.keys[0].center(), 3);
    app.update();
}

/// B1157: a match's pause puts the pad away as the menus do (its pills take taps, "Resume the Match" its way back);
/// the match being played keeps it, and Edit Touch Layout opened over the pause shows it.
#[test]
fn put_away_while_paused() {
    let _held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    assert!(super::put_away(false, false), "no match on");
    assert!(super::put_away(true, true), "a match's pause");
    assert!(!super::put_away(true, false), "a match being played");
    FRONT.store(super::put_away(true, true), Ordering::Relaxed);
    assert!(tucked(), "the pause hides the pad");
    EDITING.store(true, Ordering::Relaxed);
    assert!(!tucked(), "Edit Touch Layout over the pause shows it");
    EDITING.store(false, Ordering::Relaxed);
    FRONT.store(super::put_away(true, false), Ordering::Relaxed);
    assert!(!tucked(), "resumed, the pad is back");
}
