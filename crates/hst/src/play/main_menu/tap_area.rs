//! B1079: a finger's tap area. On a touch screen a button takes a tap anywhere within `MIN_PT` (44 logical px, the
//! least comfortable touch target Apple and Android give) round its middle each way, however small it is drawn: the
//! top bars' pills, the Singles/Doubles toggle, the little < > arrows. A tap in the ring of a button drawn over a
//! bigger one (a card, a row) or over a column's background goes to the button; one right on a small button, or on a
//! big button beside it, stays there; between two rings the nearer button takes it. Beyond the rings, the pointer's usual reach
//! (`pointer::hit_at`, its slop) still holds. The mouse keeps the drawn rects.

use super::pointer::{Act, Hit, hit_at};
use super::super::widescreen;
use bevy::math::Vec2;

/// The least tap area each way, in logical px (iOS points, Android dp, CSS px in a browser).
pub(super) const MIN_PT: f32 = 44.0;

/// What a finger at `p` (fractions of the view, `aspect` wide, `view_h` logical px tall, Menu Size `k`) taps, with
/// `slop` (640×448 px) as `hit_at`'s reach past the tap areas.
pub(super) fn tap_at(hits: &[Hit], p: Vec2, aspect: f32, k: f32, view_h: f32, slop: f32) -> Option<Act> {
    let (share, vshare) = widescreen::menu_shares(aspect, k);
    // percent of the view to the menus' 640×448 px at the 4:3 screen's scale (as `hit_at` measures)
    let (to_x, to_y) = (6.4 / share, 4.48 / vshare);
    let view_h = view_h.max(1.0);
    let (min_x, min_y) = (MIN_PT / (view_h * aspect) * 100.0 * to_x, MIN_PT / view_h * 100.0 * to_y);
    let (px, py) = (p.x * 100.0 * to_x, p.y * 100.0 * to_y);
    // each hit's bounds (x0, y0, x1, y1) in those px
    let bounds: Vec<[f32; 4]> = hits
        .iter()
        .map(|h| {
            let [x, y, w, hh] = h.rect;
            let (left, width) = widescreen::place(x, w, share, h.anchor);
            let (top, height) = widescreen::vplace_in(y, hh, vshare, h.anchor);
            [left * to_x, top * to_y, (left + width) * to_x, (top + height) * to_y]
        })
        .collect();
    let off = |b: &[f32; 4]| ((b[0] - px).max(px - b[2]).max(0.0), (b[1] - py).max(py - b[3]).max(0.0));
    let grow = |b: &[f32; 4]| (((min_x - (b[2] - b[0])) / 2.0).max(0.0), ((min_y - (b[3] - b[1])) / 2.0).max(0.0));
    let small = |b: &[f32; 4]| grow(b) != (0.0, 0.0);
    let meets = |a: &[f32; 4], b: &[f32; 4]| a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
    // the one it's right on (the last drawn on top): a small button keeps its own tap
    let on = (0..hits.len()).rev().find(|&i| off(&bounds[i]) == (0.0, 0.0));
    if let Some(i) = on
        && small(&bounds[i])
    {
        return Some(hits[i].act);
    }
    // else the nearest button whose ring it's in, if the big one it's on (if any) is under that button (a card or
    // row the button sits on) or only a background (a column's grid, which scrolls); a finger right on a big button
    // beside a small one stays on the big one
    let yields = |i: usize, j: usize| (j > i && meets(&bounds[i], &bounds[j])) || matches!(hits[i].act, Act::Grid(_));
    let ring = (0..hits.len())
        .filter(|&j| Some(j) != on && small(&bounds[j]))
        .filter(|&j| on.is_none_or(|i| yields(i, j)))
        .filter_map(|j| {
            let ((dx, dy), (gx, gy)) = (off(&bounds[j]), grow(&bounds[j]));
            (dx <= gx && dy <= gy).then(|| (dx.hypot(dy), j))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
    match (ring, on) {
        (Some((_, j)), _) => Some(hits[j].act),
        (None, Some(i)) => Some(hits[i].act),
        (None, None) => hit_at(hits, p, aspect, k, slop),
    }
}

#[cfg(test)]
#[path = "tap_area_tests.rs"]
mod tests;
