//! B1147: the select as the iPhone app runs it, where the desktop's phone-size tests and shots didn't: the window an
//! iPhone on its side gives (logical points, its safe area round the view; the scale factor drops out, a touch
//! screen's Menu Size works in logical px), Auto Menu Size fitted per screen as `fit_grid` does, the menus worked by
//! taps alone, and the on-screen pad a connected gamepad that takes the screen's seat once one of its buttons is
//! pressed (B752).

use super::super::auto_size::measured_h;
use super::super::pointer::{self, Act, Hit, tests::text_with_mods};
use super::super::safe_reach::touch_grid;
use super::super::super::widescreen::{Anchor, menu_shares};
use super::super::{Bindings, Dev, Grid, Menu, Press, Quad, Screen, Settings, Tex, drawn, fit_scale, title_bar};
use super::*;
use bevy::math::Vec2;
use bevy::prelude::Entity;

/// iPhones on their side: name, window (logical points) and the safe-area insets iOS reports (left, top, right,
/// bottom).
const IPHONES: [(&str, Vec2, [f32; 4]); 4] = [
    ("iPhone 15 Pro", Vec2::new(852.0, 393.0), [59.0, 0.0, 59.0, 21.0]),
    ("iPhone 15 Pro Max", Vec2::new(932.0, 430.0), [59.0, 0.0, 59.0, 21.0]),
    ("iPhone 13 mini", Vec2::new(812.0, 375.0), [50.0, 0.0, 50.0, 21.0]),
    ("iPhone SE", Vec2::new(667.0, 375.0), [0.0; 4]),
];

/// The iPhone's scale factor (3 on the Pro phones).
const SCALE: f32 = 3.0;

/// The Menu Size on iPhone `size` with insets `safe` while `screen` is up: Auto for the view's logical height, fitted
/// to the screen (`apply_menu_scale_on`).
fn ios_scale(size: Vec2, safe: [f32; 4], screen: Screen) -> f32 {
    let view = Vec2::new(size.x - safe[0] - safe[2], size.y - safe[1] - safe[3]);
    let a = view.x / view.y;
    let auto = Settings::default().menu_scale_on(measured_h(view.y * menu_shares(a, 1.0).1, SCALE, true), true);
    fit_scale(screen, a, auto)
}

/// The menus' grid there at that size, the touch pad's edges round it.
fn ios_grid(size: Vec2, safe: [f32; 4], screen: Screen) -> Grid {
    touch_grid(size, safe, ios_scale(size, safe, screen))
}

/// The on-screen pad's gamepad.
fn touch_pad() -> Entity {
    Entity::from_raw_u32(40).unwrap()
}

/// The local select on `size` played by touch, 1P the screen's: after a press of the on-screen pad (the pause menu,
/// the results) the seat is the pad's (B752: `touch_pad_takes_taps`), else the keyboard's.
fn ios_select(size: Vec2, safe: [f32; 4], pad_pressed: bool) -> Menu {
    let mut m = Menu { screen: Screen::Chars, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], grid: ios_grid(size, safe, Screen::Chars), ..default() };
    m.set_touch_pad(Some(touch_pad()));
    if pad_pressed {
        m.touch_pad_takes_taps(Dev::Pad(touch_pad()));
        assert_eq!(m.seats[0], Some(Dev::Pad(touch_pad())), "the pad took the screen's seat");
    }
    m
}

/// The select's hits as the app draws it: the on-screen pad among the connected pads.
fn ios_hits(m: &Menu) -> Vec<Hit> {
    let t = text_with_mods(m.mods.len());
    drawn(m, &t, &Bindings::default(), &[touch_pad()], 0, 0.0).hits
}

/// The title band and tab along the top (as `slide::tests_submenu`'s bar).
fn bar(m: &Menu) -> Vec<Quad> {
    let t = text_with_mods(0);
    let out = title_bar::chipped(None, || drawn(m, &t, &Bindings::default(), &[touch_pad()], 0, 0.0)).out;
    out.into_iter().filter(|q| q.anchor == Anchor::Span && !matches!(q.tex, Tex::Sheet(_)) && q.dst[1] < title_bar::FOOT && q.dst[1] + q.dst[3] <= 2.0 * title_bar::FOOT).collect()
}

/// The report's bar: on an iPhone the Match page and the select it opens (and its Ready-to-play confirm) are drawn at
/// one Menu Size, so the top bar keeps its size when Singles or Doubles is picked; the page's band is the select's.
#[test]
fn the_bar_keeps_its_size_on_iphones() {
    for (name, size, safe) in IPHONES {
        let view = size.y - safe[1] - safe[3];
        assert_eq!(measured_h(view, SCALE, true), view, "{name}: a touch screen's size is in points");
        let k = |s: Screen| ios_scale(size, safe, s);
        for s in [Screen::Mode, Screen::Gauntlet, Screen::Challenge, Screen::Tournament, Screen::Confirm] {
            assert_eq!(k(s), k(Screen::Chars), "{name}: {s:?} drawn at the select's Menu Size");
        }
        assert!(k(Screen::Chars) > 1.0, "{name}: still bigger than a desktop's");
        title_bar::with_taps(true, || {
            let page = Menu { screen: Screen::Mode, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], grid: ios_grid(size, safe, Screen::Mode), ..default() };
            let mut m = page.clone();
            m.step(Dev::Keys, Press { ok: true, ..default() });
            assert_eq!(m.screen, Screen::Chars, "{name}: Singles opens the select");
            m.grid = ios_grid(size, safe, Screen::Chars);
            assert!(!bar(&page).is_empty(), "{name}: the page has a bar");
            assert_eq!(bar(&m), bar(&page), "{name}: the select wears the page's bar");
        });
    }
}

/// The touch roster (F147, F136, B1079) on an iPhone, with 1P the keyboard's seat or the on-screen pad's: no face
/// until a tap, the band folded into the slim strip, the tall pills; a tap shows the face with the Confirm button,
/// and Confirm picks it.
#[test]
fn the_touch_roster_shows_on_iphones() {
    title_bar::with_taps(true, || {
        for (name, size, safe) in IPHONES {
            for pad_pressed in [false, true] {
                let at = format!("{name}, {}", if pad_pressed { "the on-screen pad's seat" } else { "the screen's seat" });
                let mut m = ios_select(size, safe, pad_pressed);
                let dev = m.seats[0].unwrap();
                assert!(m.face_hidden(0), "{at}: waits for a tap");
                assert!(m.card_columns(0).slim, "{at}: the band folded");
                assert!(super::super::settings_pill::phone_scale(&m) > 1.0, "{at}: the tall pills");
                let confirm = |m: &Menu| ios_hits(m).iter().find(|h| h.act == Act::Press(pointer::OK)).map(|h| h.rect);
                assert!(confirm(&m).is_none(), "{at}: no Confirm before a tap");
                // B1084: no button art on the select played by taps (the Singles / Doubles pill's key too)
                let t = text_with_mods(m.mods.len());
                let art = super::super::look::with_touch(true, || drawn(&m, &t, &Bindings::default(), &[touch_pad()], 0, 0.0)).out.iter().filter(|q| matches!(q.tex, Tex::Glyph(..))).count();
                assert_eq!(art, 0, "{at}: button art");
                let face = ios_hits(&m)
                    .iter()
                    .find_map(|h| match h.act {
                        Act::Cell(0, i) if tabs::unflat(&m.sections(), i).is_some_and(|(s, j)| m.sections()[s].cells[j] != m.cell(0)) => Some(i),
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("{at}: a face to tap"));
                m.point(dev, Act::Cell(0, face), true);
                assert!(!m.players[0].ready && !m.face_hidden(0), "{at}: the tap shows the face, doesn't pick it");
                assert!(confirm(&m).is_some(), "{at}: the Confirm button");
                let shown = m.cell(0);
                m.point(dev, Act::Press(pointer::OK), true);
                assert!(m.players[0].ready && m.cell(0) == shown, "{at}: Confirm picks the face shown");
            }
        }
    });
}

/// A real controller's seat keeps its own flow on an iPhone: the face shows from the start, no Confirm button.
#[test]
fn a_controller_on_an_iphone_picks_as_before() {
    let (_, size, safe) = IPHONES[0];
    let pad = Entity::from_raw_u32(41).unwrap();
    let mut m = ios_select(size, safe, false);
    (m.p1, m.seats[0]) = (Some(Dev::Pad(pad)), Some(Dev::Pad(pad)));
    assert!(!m.face_hidden(0) && !m.tap_first(0));
}
