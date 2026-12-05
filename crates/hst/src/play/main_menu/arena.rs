//! F25 (concept K4 round 3, approved 2026-12-01): the Challenge and Gauntlet screens' stage, drawn in our own style after the
//! original's Challenge Mode look: the planet seen from orbit behind the board, the classes as a column of numbered
//! medals up the right edge under a trophy. Nothing is taken from the disc: the original's orbit picture is a small
//! photo that would look soft at 1080p, so it is redrawn here as shapes that stay sharp at any size.

use super::backdrop::{self, Backdrop};
use super::frame::rounded;
use super::{Draw, INK, WHITE};

/// The stage's colours: the sky's top and foot, the planet's sea and its rim glow; F50: the photo laid over it all.
pub(super) struct Sky {
    pub top: [f32; 3],
    pub low: [f32; 3],
    pub sea: [f32; 3],
    pub glow: [f32; 3],
    pub photo: Backdrop,
}

/// Challenge: deep space over a blue planet (the original's look).
pub(super) const ORBIT: Sky = Sky { top: [4.0, 6.0, 22.0], low: [14.0, 30.0, 70.0], sea: [26.0, 62.0, 112.0], glow: [80.0, 110.0, 128.0], photo: Backdrop::Orbit };
/// Gauntlet: the same stage at dusk, the planet lit red-gold from behind.
pub(super) const DUSK: Sky = Sky { top: [10.0, 4.0, 16.0], low: [60.0, 18.0, 30.0], sea: [70.0, 26.0, 34.0], glow: [128.0, 92.0, 40.0], photo: Backdrop::Dusk };

/// Draws `f` (the screen's frame, its wall first at `d.out[from]`) with the stage in place of the wall.
pub(super) fn over_wall(d: &mut Draw, view: [f32; 4], t: f32, sky: &Sky, f: impl FnOnce(&mut Draw)) {
    let from = d.out.len();
    f(d);
    let n = d.out.len();
    stage(d, view, t, sky);
    backdrop::draw(d, sky.photo, view);
    let bg: Vec<_> = d.out.drain(n..).collect();
    d.out.splice(from..from + 1, bg);
}

/// The sky, stars and the planet's curve across the foot of `view`.
fn stage(d: &mut Draw, [l, t0, r, b]: [f32; 4], t: f32, sky: &Sky) {
    let (w, h) = (r - l, b - t0);
    let bands = 64;
    let step = h / bands as f32;
    for k in 0..bands {
        let f = k as f32 / (bands - 1) as f32;
        let c = [0, 1, 2].map(|i| sky.top[i] + (sky.low[i] - sky.top[i]) * f);
        d.q(super::Tex::Solid, [0.0; 4], [l, t0 + step * k as f32, w, step + 1.0], c, 128.0);
    }
    // stars: a fixed scatter, a few twinkling
    let mut s = 0x9e37_79b9u32;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s % 10_000) as f32 / 10_000.0
    };
    for k in 0..110 {
        let (x, y, size) = (l + rnd() * w, t0 + rnd() * h * 0.8, 0.6 + rnd() * 1.4);
        let tw = if k % 7 == 0 { 0.5 + 0.5 * (t * 2.0 + k as f32).sin() } else { 1.0 };
        rounded(d, [x, y, size, size], size / 2.0, WHITE, 40.0 + 70.0 * tw * rnd());
    }
    // the planet: a huge disc whose top arcs across the lower third, a soft rim of air, the lit limb, the night side
    let rad = w.max(h) * 1.1;
    let (cx, cy) = (l + w * 0.42, b + rad - h * 0.30);
    for (grow, a) in [(26.0, 14.0), (14.0, 26.0), (6.0, 50.0)] {
        let rr = rad + grow;
        rounded(d, [cx - rr, cy - rr, rr * 2.0, rr * 2.0], rr, sky.glow, a);
    }
    rounded(d, [cx - rad, cy - rad, rad * 2.0, rad * 2.0], rad, sky.sea, 128.0);
    let lit = [0, 1, 2].map(|i| (sky.sea[i] + sky.glow[i]) / 2.0);
    let r2 = rad * 0.995;
    rounded(d, [cx - r2 - rad * 0.01, cy - r2 + rad * 0.004, r2 * 2.0, r2 * 2.0], r2, lit, 60.0);
    let r3 = rad * 0.985;
    rounded(d, [cx - r3 + rad * 0.02, cy - r3 + rad * 0.012, r3 * 2.0, r3 * 2.0], r3, sky.sea, 128.0);
    // cloud bands drifting across the near side
    for k in 0..6 {
        let f = k as f32 / 6.0;
        let x = l + ((f * 1.7 + t * 0.004) % 1.2 - 0.1) * w;
        let y = b - h * 0.22 + h * 0.035 * k as f32 + 6.0 * (f * 9.0).sin();
        rounded(d, [x, y, w * (0.12 + 0.1 * (f * 5.0).sin().abs()), 4.0 + 3.0 * f], 4.0, WHITE, 26.0);
    }
}

/// A trophy, `s` tall, its top centre at (`cx`, `y`), in gold (F89): a flat lip over a bowl that rounds off at the
/// foot, a ring handle either side, a knot and short stem, a collar and a two-step base, all in one dark outline so
/// it reads on any backdrop and at a few pixels tall.
pub(super) fn trophy(d: &mut Draw, cx: f32, y: f32, s: f32) {
    const GOLD: [f32; 3] = [128.0, 104.0, 30.0];
    const LIGHT: [f32; 3] = [128.0, 122.0, 76.0];
    const DEEP: [f32; 3] = [100.0, 72.0, 14.0];
    let u = s / 10.0;
    let o = (0.45 * u).max(1.0);
    // each part centred on cx: (top, height, half width, corners top-left, top-right, bottom-right, bottom-left)
    let lip = (0.0, 1.0, 3.7, [0.4, 0.4, 0.3, 0.3]);
    let bowl = (0.8, 5.0, 3.2, [0.0, 0.0, 2.5, 2.5]);
    let knot = (5.3, 0.9, 1.0, [0.45; 4]);
    let stem = (6.0, 1.6, 0.5, [0.0; 4]);
    let collar = (7.4, 0.7, 1.6, [0.3; 4]);
    let step = (7.9, 0.9, 2.3, [0.3, 0.3, 0.0, 0.0]);
    let base = (8.7, 1.3, 3.0, [0.3; 4]);
    let part = |d: &mut Draw, (top, h, hw, r): (f32, f32, f32, [f32; 4]), grow: f32, rgb: [f32; 3]| {
        corners(d, [cx - hw * u - grow, y + top * u - grow, 2.0 * (hw * u + grow), h * u + 2.0 * grow], r.map(|r| r * u + grow), rgb);
    };
    // handles: rings either side, half behind the bowl, in the outline then gold
    for sx in [-1.0, 1.0] {
        let ring = [cx + sx * 3.75 * u - 1.45 * u, y + 1.3 * u, 2.9 * u, 3.0 * u];
        let r = 1.45 * u;
        rounded(d, [ring[0] - o, ring[1] - o, ring[2] + 2.0 * o, ring[3] + 2.0 * o], r + o, INK, 128.0);
        d.out.last_mut().unwrap().rim = 0.75 * u + 2.0 * o;
        rounded(d, ring, r, GOLD, 128.0);
        d.out.last_mut().unwrap().rim = 0.75 * u;
    }
    // the outline: every part grown by o in ink, then the parts in gold over it
    for p in [lip, bowl, knot, stem, collar, step, base] {
        part(d, p, o, INK);
    }
    for (p, rgb) in [(bowl, DEEP), (stem, DEEP), (knot, GOLD), (collar, GOLD), (base, DEEP), (step, GOLD), (lip, GOLD)] {
        part(d, p, 0.0, rgb);
    }
    // the bowl's gold over its deep shade, nudged left so a crescent of shade shows down the right side; a shine down
    // the left, the lip's lit top edge, the base's plaque
    corners(d, [cx - 3.2 * u, y + 0.8 * u, 5.4 * u, 4.75 * u], [0.0, 0.0, 2.6 * u, 2.6 * u], GOLD);
    rounded(d, [cx - 2.4 * u, y + 1.5 * u, 0.8 * u, 2.6 * u], 0.4 * u, WHITE, 90.0);
    rounded(d, [cx - 3.4 * u, y + 0.15 * u, 6.8 * u, 0.3 * u], 0.15 * u, LIGHT, 128.0);
    rounded(d, [cx - 1.8 * u, y + 9.1 * u, 3.6 * u, 0.5 * u], 0.2 * u, GOLD, 128.0);
}

/// A solid box in `rgb` with each corner rounded on its own (top-left, top-right, bottom-right, bottom-left).
fn corners(d: &mut Draw, rect: [f32; 4], r: [f32; 4], rgb: [f32; 3]) {
    rounded(d, rect, 0.0, rgb, 128.0);
    d.out.last_mut().unwrap().round = r.map(|r| r.min(rect[2] / 2.0).min(rect[3] / 2.0).max(0.0));
}

/// The column of medals up `[x, y, w, h]`: a trophy at the top, a header, then one medal per step, the lowest at the
/// foot. `labels` (lowest first) go in the medals; steps up to `reached` are open, `on` is the one shown now (gold).
pub(super) fn medals(d: &mut Draw, [x, y, w, h]: [f32; 4], header: &str, labels: &[String], reached: usize, on: usize) {
    let cx = x + w / 2.0;
    // the rail
    rounded(d, [x, y + 46.0, w, h - 46.0], w / 2.0, INK, 110.0);
    rounded(d, [x + 3.0, y + 49.0, w - 6.0, h - 52.0], w / 2.0 - 3.0, [30.0, 40.0, 60.0], 120.0);
    trophy(d, cx, y - 2.0, 40.0);
    d.outlined(|d| d.label(header, cx, y + 54.0, 9.0, w - 4.0, [128.0, 116.0, 60.0]));
    let n = labels.len().max(1);
    let (top, foot) = (y + 70.0, y + h - 8.0);
    let pitch = ((foot - top) / n as f32).min(w);
    let size = (pitch - 6.0).min(w - 12.0);
    for (k, label) in labels.iter().enumerate() {
        let my = foot - pitch * (k + 1) as f32 + (pitch - size) / 2.0;
        let rect = [cx - size / 2.0, my, size, size];
        let (fill, rim, ink) = if k == on {
            ([128.0, 104.0, 30.0], WHITE, INK)
        } else if k <= reached {
            ([60.0, 70.0, 92.0], [100.0; 3], WHITE)
        } else {
            ([34.0, 38.0, 48.0], [60.0; 3], [70.0; 3])
        };
        rounded(d, [rect[0] - 2.0, rect[1] - 2.0, size + 4.0, size + 4.0], size / 2.0 + 2.0, rim, 128.0);
        rounded(d, rect, size / 2.0, fill, 128.0);
        let ts = (size * 0.5).min(16.0);
        d.label(label, cx, my + (size - ts) / 2.0, ts, size - 4.0, ink);
        if k == on {
            // the pointer from the board to the medal
            rounded(d, [rect[0] - 10.0, my + size / 2.0 - 3.0, 7.0, 6.0], 3.0, [128.0, 104.0, 30.0], 128.0);
        }
    }
}
