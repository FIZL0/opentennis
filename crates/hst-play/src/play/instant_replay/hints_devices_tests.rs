//! B1093a: the replay hints' chips are made under the match's loading screen for every device a player can switch to
//! mid-match (the keyboard, the touch pad, each pad connected), so the first replay after a switch makes no picture.

use super::*;

/// Chips made by `draw` (pictures added) when, after the loading screen, the player switches to `to` and a replay's
/// three hints show.
fn made_after_switch(to: impl FnOnce(Entity) -> Last) -> usize {
    let mut w = World::new();
    w.insert_resource(Last::Keys);
    w.insert_resource(Bindings::default());
    w.init_resource::<Now>();
    w.init_resource::<AskSpot>();
    w.init_resource::<Assets<Image>>();
    let mut win = Window::default();
    win.resolution.set(1280.0, 720.0);
    w.spawn((win, PrimaryWindow));
    for p in [Piece::Ask, Piece::Skip, Piece::Camera] {
        w.spawn((p, Node::default(), Visibility::Hidden));
    }
    let pad = w.spawn(Gamepad::default()).id();
    let loading = w.spawn(crate::mode::Loading::default()).id();
    let draw = w.register_system(draw);
    w.run_system(draw).unwrap();
    w.despawn(loading);
    let before = w.resource::<Assets<Image>>().len();
    w.insert_resource(to(pad));
    w.insert_resource(Now(Shown { marker: false, ask: true, skip: true, camera: true }));
    w.run_system(draw).unwrap();
    // every hint's chip is on (drawn), so the count says what was made for it
    assert!(w.query::<(&Piece, &Visibility)>().iter(&w).all(|(_, v)| *v == Visibility::Inherited));
    w.resource::<Assets<Image>>().len() - before
}

#[test]
fn chips_ready_for_touch_after_keys() {
    assert_eq!(made_after_switch(|_| Last::Touch), 0);
}

#[test]
fn chips_ready_for_a_pad_after_keys() {
    assert_eq!(made_after_switch(Last::Pad), 0);
}

#[test]
fn chips_ready_for_keys_unchanged() {
    assert_eq!(made_after_switch(|_| Last::Keys), 0);
}
