//! F101 (concept K22, option B): the stats board's numbers set tight and lined up. Every digit one width, closer than
//! the sheet's 16-px cells; mph, % and pts small after the digits (their baseline the digits'); F134b: each value and
//! its unit centred in its cell. Drawing only.

use super::{Quad, Tex, WHITE};

/// A digit's advance and the point's and colon's (disc px): the sheet's 16-px digit cells (ink 15 wide with its
/// outline) a px apart.
const DIGIT: f32 = 14.0;
const POINT: f32 = 7.0;
/// The units' size against their sheet cells.
const UNIT: f32 = 0.6;
/// The digits' ink bottom in their 24-px cells (the units' baseline).
const BASE: f32 = 23.0;

/// The units after a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unit {
    Mph,
    Percent,
    Pts,
}

impl Unit {
    /// Its cell on the stats sheet, and its ink's left and bottom in that cell.
    fn cell(self) -> ([f32; 4], [f32; 2]) {
        match self {
            Unit::Mph => ([0.0, 24.0, 48.0, 24.0], [4.0, 20.0]),
            Unit::Percent => ([72.0, 24.0, 24.0, 24.0], [4.0, 21.0]),
            Unit::Pts => ([96.0, 24.0, 24.0, 24.0], [1.0, 22.0]),
        }
    }

    /// F115: its ink's width on the sheet (from its ink's left).
    fn ink(self) -> f32 {
        match self {
            Unit::Mph => 39.0,
            Unit::Percent => 18.0,
            Unit::Pts => 19.0,
        }
    }
}

fn quad(src: [f32; 4], dst: [f32; 4]) -> Quad {
    Quad { tex: Tex::Text, src, dst, rgb: WHITE, alpha: 128.0 }
}

/// `s`'s glyphs (digits, '.', ':') as sheet cells from x 0: each cell and its left.
fn glyphs(s: &str) -> Vec<([f32; 4], f32)> {
    let mut x = 0.0;
    let mut out = Vec::new();
    for c in s.chars() {
        let (src, adv) = match c {
            '0'..='9' => ([(c as u32 - '0' as u32) as f32 * 16.0, 0.0, 16.0, 24.0], DIGIT),
            '.' => ([160.0, 0.0, 8.0, 24.0], POINT),
            // the bar's colon, on the sheet beside "Match Time"
            ':' => ([80.0, 344.0, 8.0, 24.0], POINT),
            _ => continue,
        };
        out.push((src, x));
        x += adv;
    }
    out
}

/// How wide `s` comes out: to its last cell's ink end (a px short of the cell's).
pub(super) fn width(s: &str) -> f32 {
    glyphs(s).last().map_or(0.0, |(src, x)| x + src[2] - 1.0)
}

/// `s` with its left at `x`, its cells' top at `y`.
pub(super) fn left(out: &mut Vec<Quad>, s: &str, x: f32, y: f32) {
    for (src, at) in glyphs(s) {
        out.push(quad(src, [x + at, y, src[2], src[3]]));
    }
}

/// `s` ending at `right`.
pub(super) fn right(out: &mut Vec<Quad>, s: &str, right: f32, y: f32) {
    left(out, s, right - width(s), y);
}

/// `s` ending a px before `ux`, its unit's ink from `ux`.
fn with_unit(out: &mut Vec<Quad>, s: &str, unit: Option<Unit>, ux: f32, y: f32) {
    right(out, s, ux - 1.0, y);
    if let Some(u) = unit {
        let ([sx, sy, sw, sh], [ink, bottom]) = u.cell();
        out.push(quad([sx, sy, sw, sh], [ux - ink * UNIT, y + BASE - bottom * UNIT, sw * UNIT, sh * UNIT]));
    }
}

/// F115: `s` and its unit centred together in `from`..`to` (the Match Rating's team cell).
pub(super) fn centred(out: &mut Vec<Quad>, s: &str, unit: Unit, (from, to): (f32, f32), y: f32) {
    let w = width(s) + 1.0 + unit.ink() * UNIT;
    with_unit(out, s, Some(unit), (from + to - w) / 2.0 + width(s) + 1.0, y);
}

/// F134b: `s` and its unit (if any) centred together in its cell `from`..`to`.
pub(super) fn centre(out: &mut Vec<Quad>, s: &str, unit: Option<Unit>, (from, to): (f32, f32), y: f32) {
    let w = width(s) + unit.map_or(0.0, |u| 1.0 + u.ink() * UNIT);
    with_unit(out, s, unit, (from + to - w) / 2.0 + width(s) + 1.0, y);
}

/// A rate with one decimal ("80.0").
pub(super) fn rate(v: f32) -> String {
    let tenths = (v * 10.0) as u32;
    format!("{}.{}", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Digits one width apart and ending where asked; the unit after them, small, its ink on the digits' baseline.
    #[test]
    fn tight_and_aligned() {
        let mut out = Vec::new();
        with_unit(&mut out, "80.0", Some(Unit::Percent), 206.0, 100.0);
        let lefts: Vec<f32> = out[..4].iter().map(|q| q.dst[0]).collect();
        assert_eq!([lefts[1] - lefts[0], lefts[2] - lefts[1], lefts[3] - lefts[2]], [DIGIT, DIGIT, POINT]);
        assert_eq!(out[3].dst[0] + 15.0, 205.0);
        let u = out[4];
        assert!((u.dst[1] + 21.0 * UNIT - (100.0 + BASE)).abs() < 1e-4 && u.dst[3] < 24.0, "{u:?}");
        // the same right end with no unit
        let mut out = Vec::new();
        with_unit(&mut out, "4", None, 206.0, 100.0);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].dst[0] + 15.0, 205.0);
        assert_eq!((rate(80.0), rate(0.0), rate(100.0)), ("80.0".to_string(), "0.0".to_string(), "100.0".to_string()));
        assert_eq!(width("00:00:49"), 5.0 * DIGIT + 2.0 * POINT + 15.0);
    }

    /// F134b: the longest values centred inside a 94-px cell with room to spare; a centred value and its unit about
    /// the cell's middle.
    #[test]
    fn longest_fits() {
        for (s, u) in [("100.0", Some(Unit::Percent)), ("999", Some(Unit::Mph)), ("9999", None)] {
            let mut out = Vec::new();
            centre(&mut out, s, u, (138.0, 232.0), 0.0);
            let l = out[0].dst[0];
            let r = l + width(s) + u.map_or(0.0, |u| 1.0 + u.ink() * UNIT);
            assert!(l >= 140.0 && r <= 230.0, "{s}: {l} {r}");
        }
        let mut out = Vec::new();
        centred(&mut out, "51", Unit::Pts, (40.0, 232.0), 0.0);
        let (l, u) = (out[0].dst[0], out[2]);
        let r = u.dst[0] + (1.0 + Unit::Pts.ink()) * UNIT;
        assert!(((l + r) / 2.0 - 136.0).abs() < 1e-3, "{l} {r}");
        // F134b: a stat's value centred in its cell, with or without a unit
        for (s, u) in [("4", None), ("100.0", Some(Unit::Percent)), ("115", Some(Unit::Mph))] {
            let mut out = Vec::new();
            centre(&mut out, s, u, (40.0, 232.0), 0.0);
            let l = out[0].dst[0];
            let r = l + width(s) + u.map_or(0.0, |u| 1.0 + u.ink() * UNIT);
            if let Some(u) = u {
                assert!((out.last().unwrap().dst[0] + u.cell().1[0] * UNIT - (l + width(s) + 1.0)).abs() < 1e-3);
            }
            assert!(((l + r) / 2.0 - 136.0).abs() < 1e-3, "{s}: {l} {r}");
        }
    }
}
