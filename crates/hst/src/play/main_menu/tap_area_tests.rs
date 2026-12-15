//! B1079: phones' menus big enough to touch: Auto Menu Size and the 44 pt tap areas.

use super::super::pointer::{Act, Hit, tests::hits};
use super::super::safe_reach::touch_grid;
use super::super::super::widescreen::{self, Anchor};
use super::super::{Dev, Menu, Screen, Settings};
use super::{MIN_PT, tap_at};
use bevy::math::Vec2;
use bevy::prelude::default;

/// An iPhone on its side (logical px).
const PHONE: Vec2 = Vec2::new(874.0, 402.0);

/// Where the middle of `r` (a hit's rect, drawn as `anchor` places it) is in the view, plus `off` logical px.
fn at(r: [f32; 4], anchor: Anchor, k: f32, off: Vec2) -> Vec2 {
    let aspect = PHONE.x / PHONE.y;
    let (share, vshare) = widescreen::menu_shares(aspect, k);
    let (left, width) = widescreen::place(r[0], r[2], share, anchor);
    let (top, height) = widescreen::vplace_in(r[1], r[3], vshare, anchor);
    Vec2::new((left + width / 2.0) / 100.0, (top + height / 2.0) / 100.0) + off / PHONE
}

fn tap(hits: &[Hit], p: Vec2, k: f32) -> Option<Act> {
    tap_at(hits, p, PHONE.x / PHONE.y, k, PHONE.y, 12.0)
}

/// Auto Menu Size on a phone is well over 100% (a phone on its side, ~390-410 px tall, gets ~140%); a tablet stays
/// at 100%, a desktop window of the same size too, and a Menu Size the player set wins everywhere.
#[test]
fn a_phone_defaults_to_a_bigger_menu_size() {
    let auto = Settings::default();
    for h in [360.0, 375.0, 393.0, 402.0, 412.0] {
        let k = auto.menu_scale_on(h, true);
        assert!(k >= 1.35, "a phone {h} px tall gets {k}");
    }
    assert_eq!(auto.menu_scale_on(768.0, true), 1.0, "a tablet");
    assert_eq!(auto.menu_scale_on(402.0, false), 1.0, "a desktop window");
    for t in [5, 10, 13] {
        let set = Settings { menu_size: t, ..default() };
        assert_eq!(set.menu_scale_on(402.0, true), t as f32 / 10.0, "Menu Size {t}0% on a phone");
    }
}

/// A small pill takes a tap 20 px above its middle (past `pointer`'s slop), a tap right on its neighbour stays
/// there, and on a big card under it a tap in the pill's ring goes to the pill, one farther out to the card; a
/// finger right on a big button beside it stays there.
#[test]
fn a_small_pill_takes_taps_in_44_px_round_it() {
    let (a, b, card) = (Act::Wheel(false), Act::Wheel(true), Act::Tab(3));
    let pill_a = Hit { rect: [300.0, 100.0, 30.0, 14.0], anchor: Anchor::Centre, act: a };
    let pill_b = Hit { rect: [332.0, 100.0, 30.0, 14.0], anchor: Anchor::Centre, act: b };
    let under = Hit { rect: [200.0, 50.0, 240.0, 200.0], anchor: Anchor::Centre, act: card };
    let k = 1.0;
    let mid = |h: &Hit, off: Vec2| at(h.rect, h.anchor, k, off);
    let lone = [pill_a];
    assert_eq!(super::super::pointer::hit_at(&lone, mid(&pill_a, Vec2::new(0.0, 20.0)), PHONE.x / PHONE.y, k, 12.0), None, "pointer alone misses");
    for off in [Vec2::new(0.0, 20.0), Vec2::new(0.0, -20.0)] {
        assert_eq!(tap(&lone, mid(&pill_a, off), k), Some(a), "{off}");
    }
    assert_eq!(tap(&lone, mid(&pill_a, Vec2::new(0.0, 40.0)), k), None, "far below");
    let both = [under, pill_a, pill_b];
    assert_eq!(tap(&both, mid(&pill_b, Vec2::new(-12.0, 0.0)), k), Some(b), "right on b, in a's ring");
    assert_eq!(tap(&both, mid(&pill_a, Vec2::new(0.0, 18.0)), k), Some(a), "a's ring over the card");
    assert_eq!(tap(&both, mid(&pill_a, Vec2::new(0.0, 60.0)), k), Some(card), "the card past the ring");
    // a big button beside the pill (not under it) keeps a finger that's right on it
    let row = Hit { rect: [200.0, 116.0, 240.0, 30.0], anchor: Anchor::Centre, act: card };
    assert_eq!(tap(&[pill_a, row], mid(&pill_a, Vec2::new(0.0, 18.0)), k), Some(card), "right on the row beside it");
}

/// The character select's top bar on a phone at its Auto Menu Size: Settings and Mode (Singles/Doubles) each take a
/// tap `MIN_PT` / 2 - 1 px above, below and either side of their middle.
#[test]
fn the_selects_pills_take_44_px_taps() {
    let k = Settings::default().menu_scale_on(PHONE.y, true);
    for doubles in [false, true] {
        let m = Menu { screen: Screen::Chars, doubles, seats: [Some(Dev::Keys), None, None, None], grid: touch_grid(PHONE, [0.0; 4], k), ..default() };
        let hs = hits(&m).0;
        for act in [Act::Press(super::super::settings_pill::TAP), Act::Press(super::super::mode_local::TAP)] {
            let h = hs.iter().find(|h| h.act == act).unwrap_or_else(|| panic!("no {act:?} pill"));
            let r = MIN_PT / 2.0 - 1.0;
            for off in [Vec2::new(0.0, r), Vec2::new(0.0, -r), Vec2::new(r, 0.0), Vec2::new(-r, 0.0)] {
                assert_eq!(tap(&hs, at(h.rect, h.anchor, k, off), k), Some(act), "doubles {doubles}: {off} from {:?}", h.rect);
            }
        }
    }
}

/// The select's Settings and Singles/Doubles pills are drawn as tall as the Back pill on a touch screen (a third
/// taller than off touch), on one middle line; a mouse's select keeps them as they were.
#[test]
fn the_selects_pills_are_drawn_taller_on_touch() {
    use super::super::roster::PY;
    let mode = |m: &Menu| hits(m).0.into_iter().find(|h| h.act == Act::Press(super::super::mode_local::TAP)).expect("the Mode pill").rect;
    let seats = [Some(Dev::Keys), None, None, None];
    let k = Settings::default().menu_scale_on(PHONE.y, true);
    let touch = Menu { screen: Screen::Chars, seats, grid: touch_grid(PHONE, [0.0; 4], k), ..default() };
    let desk = Menu { screen: Screen::Chars, seats, grid: super::super::Grid::fit_at(16.0 / 9.0, 1.0), ..default() };
    let settings = hits(&touch).0.into_iter().find(|h| h.act == Act::Press(super::super::settings_pill::TAP)).expect("the Settings pill").rect;
    for (r, h) in [(mode(&touch), 40.0), (settings, 40.0), (mode(&desk), 30.0)] {
        assert!((r[3] - h * PY).abs() < 1e-3, "{r:?} not {h} tall");
    }
    let t = mode(&touch);
    assert!(((t[1] + t[3] / 2.0) - (settings[1] + settings[3] / 2.0)).abs() < 1e-3, "one middle line");
}
