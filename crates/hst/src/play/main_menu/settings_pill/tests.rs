//! B1007: the Settings pill on a phone on its side with the touch pad on.

use super::super::pointer::{Act, Hit, tests::hits};
use super::super::safe_reach::touch_grid;
use super::super::{Dev, Menu, Screen, online};
use super::TAP;
use bevy::math::Vec2;
use bevy::prelude::default;

/// Touch screens on their sides: iPhones (with and without the notch and home bar insets), a 16:9 window and 4:3-ish
/// tablets.
const PHONES: [(f32, f32, [f32; 4]); 5] = [(852.0, 393.0, [59.0, 0.0, 59.0, 21.0]), (874.0, 402.0, [0.0; 4]), (1280.0, 720.0, [0.0; 4]), (1024.0, 768.0, [0.0, 24.0, 0.0, 20.0]), (1180.0, 820.0, [0.0; 4])];

/// The pill's hit, if drawn.
fn pill(m: &Menu) -> Option<Hit> {
    hits(m).0.into_iter().find(|h| h.act == Act::Press(TAP))
}

/// Whether `a` and `b` (left, top, width, height) overlap.
fn meets(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] - 0.01 && a[0] + a[2] > b[0] + 0.01 && a[1] < b[1] + b[3] - 0.01 && a[1] + a[3] > b[1] + 0.01
}

/// The pill is on the view, no other hit drawn over it, and a tap on it opens the Settings pages; Back returns to the
/// screen it was on.
fn opens_settings(mut m: Menu, at: &str) {
    let back = m.screen;
    let h = pill(&m).unwrap_or_else(|| panic!("{at}: no Settings pill"));
    let r = h.rect;
    let [l, t, rr, _] = m.grid.view;
    assert!(r[0] >= l - 0.01 && r[1] >= t - 0.01 && r[0] + r[2] <= rr + 0.01, "{at}: pill {r:?} off the view {:?}", m.grid.view);
    let all = hits(&m).0;
    let i = all.iter().position(|x| x.act == Act::Press(TAP)).unwrap();
    for o in &all[i + 1..] {
        assert!(!meets(r, o.rect), "{at}: {:?} at {:?} drawn over the pill {r:?}", o.act, o.rect);
    }
    m.point(Dev::Keys, h.act, true);
    assert_eq!(m.screen, Screen::Display, "{at}: the tap opens Settings");
    m.step(Dev::Keys, super::super::Press { back: true, ..default() });
    assert_eq!(m.screen, back, "{at}: Back returns");
}

/// The local character select: the pill right of the title, before the Mode pill, a tap opens Settings.
#[test]
fn the_select_pill_opens_settings() {
    for (w, h, safe) in PHONES {
        for doubles in [false, true] {
            let m = Menu { screen: Screen::Chars, doubles, seats: [Some(Dev::Keys), None, None, None], grid: touch_grid(Vec2::new(w, h), safe, 1.0), ..default() };
            let at = format!("select {w}x{h} {safe:?} doubles {doubles}");
            let r = pill(&m).unwrap_or_else(|| panic!("{at}: no Settings pill")).rect;
            // B1116: right of the shared title tab, under the shoulder row (`roster::pad_tests`), so on a 4:3 tablet past
            // the middle
            let [l, _, rr, _] = m.grid.view;
            assert!(r[0] >= l && r[0] + r[2] <= rr, "{at}: pill {r:?} off the view");
            let mode = hits(&m).0.into_iter().find(|h| h.act == Act::Press(super::super::mode_local::TAP)).expect("the Mode button").rect;
            assert!(r[0] + r[2] <= mode[0], "{at}: pill {r:?} into the Mode pill {mode:?}");
            opens_settings(m, &at);
        }
    }
}

/// The online lobby and its select, host and guest: the pill left of Copy link, a tap opens Settings.
#[test]
fn the_lobby_pill_opens_settings() {
    for (w, h, safe) in PHONES {
        for screen in [Screen::Lobby, Screen::Chars] {
            for hosting in [true, false] {
                let mut m = Menu { screen: Screen::Lobby, grid: touch_grid(Vec2::new(w, h), safe, 1.0), ..default() };
                online::sample(&mut m);
                m.net.hosting = hosting;
                m.screen = screen;
                let g = m.lobby_geo();
                let at = format!("{screen:?} {w}x{h} {safe:?} hosting {hosting}");
                let r = pill(&m).unwrap_or_else(|| panic!("{at}: no Settings pill")).rect;
                // the lobby's top bar drops under the touch pad's shoulder row (B936b), the pill with it
                let row = m.grid.reach.row.unwrap();
                assert!(r[1] >= row - 0.01, "{at}: pill {r:?} under the shoulder row (to {row})");
                let tab = m.lobby_tab_end();
                assert!(r[0] >= tab - 0.01, "{at}: pill {r:?} into the title tab (to {tab})");
                for b in [g.copy, g.public, g.code, g.mode].into_iter().filter(|b| b[2] > 0.0) {
                    assert!(!meets(r, b), "{at}: pill {r:?} over a top bar button {b:?}");
                }
                opens_settings(m, &at);
            }
        }
    }
}

/// Off a touch screen (no pad) the select and the lobby look as they did: the legend's Settings key is the way there.
#[test]
fn no_pill_without_touch() {
    let m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..default() };
    assert!(pill(&m).is_none());
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    online::sample(&mut m);
    assert!(pill(&m).is_none());
}

/// Not while a name picker types (the Settings key is a letter there).
#[test]
fn no_pill_while_typing_a_name() {
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], grid: touch_grid(Vec2::new(852.0, 393.0), [59.0, 0.0, 59.0, 21.0], 1.0), ..default() };
    m.names.open[0] = Some(super::super::names::Picker::Typing("AB".into(), 0));
    assert!(pill(&m).is_none());
}

