//! F154c: a touch card's costume stepper, hand and Favorite star, whole band and slim strip.

use super::super::super::pointer::{self, Act, tests::hits, tests::text_with_mods};
use super::super::super::safe_reach::touch_grid;
use super::super::super::{Dev, Grid, Quad, Settings, drawn};
use super::super::touch_band_tests::a_mod;
use super::*;
use bevy::math::Vec2;

/// An iPhone on its side, a 16:9 screen and a 4:3 tablet (logical px).
const SIZES: [Vec2; 3] = [Vec2::new(874.0, 402.0), Vec2::new(1280.0, 720.0), Vec2::new(1024.0, 768.0)];

/// The local roster played by touch on a `size` screen, 1P's face tapped, with mods enough to scroll.
fn roster(size: Vec2, doubles: bool) -> Menu {
    let k = Settings::default().menu_scale_on(size.y, true);
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], doubles, grid: touch_grid(size, [0.0; 4], k), ..default() };
    m.mods = (0..40).map(a_mod).collect();
    m.players[0].shown = true;
    m
}

/// The taps of `<`, `>`, the hand and the star in 1P's top band (a favorite tile's corner star is lower).
fn taps(m: &Menu) -> Vec<[f32; 4]> {
    let grid = m.card_columns(0).parts(0).grid;
    let hs = hits(m).0;
    let acts = [pointer::press(|k| k.prev = true), pointer::press(|k| k.next = true), pointer::press(|k| k.hand = true), pointer::press(|k| k.card = true)];
    acts.iter()
        .map(|a| {
            let all: Vec<_> = hs.iter().filter(|h| h.act == *a && h.rect[1] + h.rect[3] <= grid[1] + 1e-3).map(|h| h.rect).collect();
            assert_eq!(all.len(), 1, "one tap for {a:?}: {all:?}");
            all[0]
        })
        .collect()
}

fn quads(m: &Menu, mods: usize) -> Vec<Quad> {
    drawn(m, &text_with_mods(mods), &Bindings::default(), &[], 0, 0.0).out
}

/// Whole and slim, singles and doubles, the four taps stand side by side on the card, `<` leftmost, none over
/// another. In the whole band each is `MIN_TAP` high, and wide too with two cards; four cards on a phone or tablet have no
/// room for that, so they share the row. In the slim strip they take all the height between the header and the grid.
#[test]
fn the_controls_are_finger_sized() {
    for size in SIZES {
        for doubles in [false, true] {
            for slim in [false, true] {
                let mut m = roster(size, doubles);
                if slim {
                    assert!(m.scroll_by(0, 1));
                }
                let at = m.card_columns(0).parts(0);
                let ts = taps(&m);
                let what = format!("{size} doubles {doubles} slim {slim}: {ts:?} on {:?}", at.card);
                for w in ts.windows(2) {
                    assert!(w[0][0] + w[0][2] <= w[1][0] + 1e-3, "apart, in order: {what}");
                }
                for t in &ts {
                    assert!(t[0] >= at.card[0] - 1e-3 && t[0] + t[2] <= at.card[0] + at.card[2] + 1e-3, "on the card: {what}");
                    assert!(doubles || t[2] >= MIN_TAP - 1e-3, "a finger wide: {what}");
                    assert!(t[2] >= 20.0, "never a sliver: {what}");
                    assert!(slim || t[3] >= MIN_TAP - 1e-3, "a finger high: {what}");
                    assert!(!slim || t[3] >= at.top[3], "as high as the strip: {what}");
                }
            }
        }
    }
}

/// The whole band's controls are drawn in the info block, off the portrait and above the medium card's stats, each
/// box inside its own taps' reach.
#[test]
fn the_controls_are_in_the_info_block() {
    for size in SIZES {
        for doubles in [false, true] {
            let c = roster(size, doubles).card_columns(0);
            let (at, s) = (c.parts(0), spots(c.control_row(0)));
            for b in [s.stepper, s.hand, s.star] {
                assert!(b[2] > 0.0 && b[0] >= at.info[0] - 1e-3 && b[0] + b[2] <= at.info[0] + at.info[2] + 1e-3, "{size} {doubles}: {b:?} in {:?}", at.info);
                assert!(at.preview[0] + at.preview[2] <= b[0] + 1e-3, "{size} {doubles}: {b:?} off the portrait {:?}", at.preview);
                assert!(c.wide || b[1] + b[3] <= at.stats[1] + 1e-3, "{size} {doubles}: {b:?} above the stats {:?}", at.stats);
            }
            assert!(s.stepper[0] + s.stepper[2] <= s.hand[0] && s.hand[0] + s.hand[2] <= s.star[0], "{size} {doubles}: {s:?}");
        }
    }
}

/// The slim strip has the character's face and, for a disc character, its tier pill; a mod has none.
#[test]
fn the_slim_strip_has_the_face_and_tier() {
    let inks = |m: &Menu| {
        let top = m.card_columns(0).parts(0).top;
        let inside = |q: &&Quad| q.dst[1] >= top[1] - 1.0 && q.dst[1] + q.dst[3] <= top[1] + top[3] + 1.0 && q.dst[0] < top[0] + top[2];
        let out = quads(m, 40);
        let face = out.iter().filter(inside).any(|q| matches!(q.tex, Tex::Icon(_)));
        (face, out.iter().filter(inside).filter(|q| q.tex == Tex::Solid).map(|q| q.rgb).collect::<Vec<_>>())
    };
    for size in SIZES {
        let mut m = roster(size, false);
        m.scroll_by(0, 1);
        for (who, fill) in [(Who::Disc(0), Some(0x2f9e4a)), (Who::Disc(3), Some(0xf2b824)), (Who::Disc(8), Some(0xd8342c)), (Who::Mod(0), None)] {
            m.put(0, Some(who));
            let (face, fills) = inks(&m);
            assert!(face, "{size} {who:?}: the face");
            for t in [0x2f9e4a, 0xf2b824, 0xd8342c] {
                assert_eq!(fills.contains(&hex(t)), fill == Some(t), "{size} {who:?}: tier {t:x}");
            }
        }
    }
}

/// Each tap does its button's work, and a character with one costume has no `<` `>` taps.
#[test]
fn the_taps_work() {
    let mut m = roster(SIZES[0], false);
    m.put(0, Some(Who::Disc(0)));
    let was = m.players[0].costume;
    m.point(Dev::Keys, pointer::press(|k| k.next = true), true);
    assert_ne!(m.players[0].costume, was, "> steps the costume");
    m.point(Dev::Keys, pointer::press(|k| k.prev = true), true);
    assert_eq!(m.players[0].costume, was, "< steps it back");
    m.put(0, Some(Who::Mod(0)));
    let grid = m.card_columns(0).parts(0).grid;
    let steps = |a: Act| hits(&m).0.iter().any(|h| h.act == a && h.rect[1] < grid[1]);
    assert!(!steps(pointer::press(|k| k.prev = true)) && !steps(pointer::press(|k| k.next = true)), "one costume: nothing to step");
}

/// Off touch the card keeps its pills with their key caps.
#[test]
fn off_touch_the_pills_stay() {
    let mut m = roster(SIZES[1], false);
    assert!(m.touch_controls(0, true));
    m.grid = Grid::fit_at(16.0 / 9.0, 1.0);
    assert!(!m.touch_controls(0, true));
}
