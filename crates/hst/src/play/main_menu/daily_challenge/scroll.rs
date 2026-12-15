//! B1080: the Daily page where it doesn't fit (a big Menu Size, a short or narrow window): what runs past the area
//! scrolls in it, following the cursor so the pad, the wheel and a finger's drag (each steps the cursor) all scroll it.
//! The page is drawn moved up, then cut to the area (pictures and words cut alike, taps too), and a thin bar beside it
//! says where it is.

use super::super::{Draw, GOLD, Screen, pointer};
use super::super::look;

/// How far up a page `total` tall scrolls in an area `room` tall to show `[a, b]` (down from the page's top): not at
/// all where it fits; else the stretch centred, or its top at the area's top where it's taller than the area, held
/// inside the page.
pub(in crate::play::main_menu) fn offset(total: f32, room: f32, [a, b]: [f32; 2]) -> f32 {
    if total <= room + 0.01 {
        return 0.0;
    }
    let off = if b - a <= room { (a + b - room) / 2.0 } else { a };
    off.clamp(0.0, total - room)
}

/// B1113: how far up a page `total` tall scrolls in the area `band` on screen `s`: `normal` (its cursor's, as
/// [`offset`] puts it) until a finger drags it; then where the finger leaves it (pixel for pixel, `pointer::pull`),
/// moved only to show `[a, b]` (down from the page's top) when the cursor moves to another row `sel`.
pub(in crate::play::main_menu) fn held(d: &Draw, s: Screen, band: [f32; 4], total: f32, (sel, [a, b]): (usize, [f32; 2]), normal: f32) -> f32 {
    let room = band[3];
    if total <= room + 0.01 {
        return normal;
    }
    let l = pointer::pull::List { band, anchor: d.anchor, per: 1.0, end: total - room, room, sel: (sel, a, b) };
    pointer::pull::shift(Some(s), &l, normal)
}

/// Where the quads and taps drawn from here on start, for [`clip`].
pub(in crate::play::main_menu) fn mark(d: &Draw) -> (usize, usize) {
    (d.out.len(), d.hits.len())
}

/// Cuts what was drawn since `from` ([`mark`]) to the band `top..bottom`: quads cut (the picture with them), those
/// wholly outside dropped; taps alike, so nothing scrolled out shows or takes a tap.
pub(in crate::play::main_menu) fn clip(d: &mut Draw, (q, h): (usize, usize), [top, bottom]: [f32; 2]) {
    let mut k = q;
    while k < d.out.len() {
        let quad = &mut d.out[k];
        let [x, y, w, hh] = quad.dst;
        let (y1, y2) = (y.max(top), (y + hh).min(bottom));
        if y2 <= y1 {
            d.out.remove(k);
            continue;
        }
        if (y1, y2) != (y, y + hh) {
            let [sx, sy, sw, sh] = quad.src;
            let f = sh / hh;
            quad.src = [sx, sy + (y1 - y) * f, sw, (y2 - y1) * f];
            quad.dst = [x, y1, w, y2 - y1];
            if y1 > y {
                quad.round[0] = 0.0;
                quad.round[1] = 0.0;
            }
            if y2 < y + hh {
                quad.round[2] = 0.0;
                quad.round[3] = 0.0;
            }
        }
        k += 1;
    }
    let mut k = h;
    while k < d.hits.len() {
        let [x, y, w, hh] = d.hits[k].rect;
        let (y1, y2) = (y.max(top), (y + hh).min(bottom));
        if y2 <= y1 {
            d.hits.remove(k);
            continue;
        }
        d.hits[k].rect = [x, y1, w, y2 - y1];
        k += 1;
    }
}

/// The scroll bar at `x` down the band `top..bottom`: its thumb the share of the page on view, where it's scrolled to.
/// Nothing where the page fits.
pub(in crate::play::main_menu) fn bar(d: &mut Draw, x: f32, [top, bottom]: [f32; 2], total: f32, off: f32) {
    let room = bottom - top;
    if total <= room + 0.01 {
        return;
    }
    // (in tenths of a unit: the bar counts whole steps)
    let n = |v: f32| (v * 10.0).round() as usize;
    look::scroll_bar(d, [x, top, 4.0, room], GOLD, n(room), n(total), n(off), n(total - room));
}
