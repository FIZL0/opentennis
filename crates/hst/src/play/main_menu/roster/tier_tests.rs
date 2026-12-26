//! F154a: the play style and skill tier strip on the portrait.

use super::super::super::pointer::tests::text_with_mods;
use super::super::super::{Anchor, Dev, Grid, Quad, Screen, drawn};
use super::super::touch_band_tests::a_mod;
use super::*;

fn draw_on(text: &Text) -> Draw<'_> {
    Draw { out: Vec::new(), text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 }
}

/// Each tier by its character, as the original's select groups them; none for a mod or Random.
#[test]
fn the_tier_is_the_disc_characters_grade() {
    let text = text_with_mods(1);
    let mut m = Menu { mods: vec![a_mod(0)], ..default() };
    for (ch, tier) in [(0, 0), (5, 0), (3, 1), (13, 1), (8, 2), (11, 2)] {
        m.put(0, Some(Who::Disc(ch)));
        assert_eq!(strip_of(&m, &text, 0).unwrap().tier, Some(tier), "character {ch}");
    }
    m.put(0, Some(Who::Mod(0)));
    assert_eq!(strip_of(&m, &text, 0).map(|s| s.tier), Some(None), "a mod: its play style, no tier");
    m.put(0, None);
    assert_eq!(strip_of(&m, &text, 0), None, "Random: nothing");
}

/// The strip is flush with the portrait's foot and sides, no higher than [`height`] says, its words inside, stacked in
/// a narrow portrait and side by side in a wide one.
#[test]
fn the_strip_fills_the_portraits_foot() {
    let text = text_with_mods(0);
    for w in [45.0, 70.0, 120.0, 400.0] {
        for tier in [None, Some(0), Some(1), Some(2)] {
            let mut d = draw_on(&text);
            let s = Some(Strip { style: ["Baseline Player", "Baseline"], tier });
            let well @ [x, y, _, h] = [10.0, 20.0, w, 90.0];
            let up = height(&d, s, w);
            draw(&mut d, s, well);
            let bands: Vec<_> = d.out.iter().filter(|q| q.tex == Tex::Solid).map(|q| q.dst).collect();
            assert_eq!(bands.len(), 1 + usize::from(tier.is_some()), "{w} {tier:?}");
            let area: f32 = bands.iter().map(|b| b[2] * b[3]).sum();
            assert!((area - w * up).abs() < 0.1, "{w} {tier:?}: the bands cover {up} up the foot: {bands:?}");
            for q in &d.out {
                let [qx, qy, qw, qh] = q.dst;
                // a letter's cell has a pad round it
                let pad = if q.tex == Tex::Font { 3.0 } else { 1e-3 };
                assert!(qx >= x - pad && qx + qw <= x + w + pad && qy >= y + h - up - pad && qy + qh <= y + h + pad, "{w} {tier:?}: {:?} outside", q.dst);
            }
        }
    }
    let d = draw_on(&text);
    let s = Some(Strip { style: ["Net Player", "Net Player"], tier: Some(2) });
    assert!(height(&d, s, 60.0) > height(&d, s, 400.0), "stacked where narrow, one row where wide");
}

/// Four human cards at 16:9 and 4:3: the 3D character stands above the strip.
#[test]
fn the_figure_stands_over_the_strip() {
    let text = Text { glyphs: super::super::super::super::glyph_sheet::glyphs().map.clone(), ..text_with_mods(0) };
    for aspect in [16.0 / 9.0, 4.0 / 3.0] {
        let mut m = Menu { screen: Screen::Chars, doubles: true, grid: Grid::fit(aspect), ..default() };
        m.seats = [Some(Dev::Keys), None, None, None];
        for (q, seat) in m.seats.iter_mut().enumerate().skip(1) {
            *seat = Some(Dev::Pad(Entity::from_bits(q as u64)));
        }
        for p in 0..4 {
            m.put(p, Some(Who::Disc(p)));
        }
        let quads: Vec<Quad> = drawn(&m, &text, &super::super::super::super::controls::Bindings::default(), &[], 0, 0.0).out;
        for p in 0..4 {
            let at = m.columns().parts(p);
            let fig = quads.iter().find(|q| q.tex == Tex::Preview(p)).expect("the figure").dst;
            let up = height(&draw_on(&text), strip_of(&m, &text, p), at.preview[2]);
            assert!(up > 0.0 && fig[1] + fig[3] <= at.preview[1] + at.preview[3] - up + 1e-3, "{aspect} {p}: {fig:?} over the strip");
        }
    }
}
