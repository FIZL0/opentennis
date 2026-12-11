//! B1009: the local character select on a phone on its side with the touch pad on: its top bar under the pad's
//! shoulder row (L1, R1, Select, Start), as the online lobby's (`pad_drop`).

use super::super::pointer::{Act, tests::hits};
use super::super::safe_reach::touch_grid;
use super::super::{Dev, Menu, Press, Screen};
use bevy::math::Vec2;
use bevy::prelude::default;

/// iPhones on their sides (with and without the notch and home bar insets), a 16:9 window and a tablet.
const PHONES: [(f32, f32, [f32; 4]); 5] = [(852.0, 393.0, [59.0, 0.0, 59.0, 21.0]), (852.0, 393.0, [0.0; 4]), (874.0, 402.0, [62.0, 0.0, 62.0, 21.0]), (1280.0, 720.0, [0.0; 4]), (1180.0, 820.0, [0.0; 4])];

/// The title tab (Back), the Mode (Singles / Doubles) pill and the Settings pill start under the shoulder row; the cards start
/// under the top bar and keep a row of tiles.
#[test]
fn the_top_bar_clears_the_shoulder_row() {
    for (w, h, safe) in PHONES {
        for doubles in [false, true] {
            let m = Menu { screen: Screen::Chars, doubles, seats: [Some(Dev::Keys), None, None, None], grid: touch_grid(Vec2::new(w, h), safe, 1.0), ..default() };
            let at = format!("{w}x{h} {safe:?} doubles {doubles}");
            let row = m.grid.reach.row.expect("the shoulder row");
            let all = hits(&m).0;
            let find = |a: Act, what: &str| all.iter().find(|h| h.act == a).unwrap_or_else(|| panic!("{at}: no {what}")).rect;
            let back = find(Act::Press(Press { back: true, ..default() }), "Back pill");
            let mode = find(Act::Press(super::super::mode_local::TAP), "Mode pill");
            let gear = find(Act::Press(super::super::settings_pill::TAP), "Settings pill");
            for (what, r) in [("Mode", mode), ("Settings", gear)] {
                assert!(r[1] >= row - 0.01, "{at}: {what} {r:?} under the shoulder row (to {row})");
            }
            // B1116: Back is the shared title tab, its band dropped under the row; its tap area reaches up past the
            // band to the window's top as the lobby's does, and well under the row
            assert!(m.pad_drop() >= row - m.grid.view[1] - 0.01 && back[1] + back[3] >= row + 30.0, "{at}: Back {back:?} under the shoulder row (to {row})");
            let c = m.columns();
            let foot = [mode, gear].iter().map(|r| r[1] + r[3]).fold(0.0, f32::max);
            assert!(c.first[1] >= foot - 0.01, "{at}: cards at {} into the top bar (to {foot})", c.first[1]);
            assert!(c.whole, "{at}: cards under their least height");
        }
    }
}

/// Off a touch screen the top bar stays where it was.
#[test]
fn no_pad_no_drop() {
    let m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..default() };
    assert_eq!(super::pad_drop_local(&m), 0.0);
}
