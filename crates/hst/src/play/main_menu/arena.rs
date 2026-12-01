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

/// A trophy, `s` tall, its top centre at (`cx`, `y`), in gold.
pub(super) fn trophy(d: &mut Draw, cx: f32, y: f32, s: f32) {
    const GOLD: [f32; 3] = [128.0, 104.0, 30.0];
    const DEEP: [f32; 3] = [96.0, 70.0, 14.0];
    let u = s / 10.0;
    // handles: rings either side, behind the cup
    for sx in [-1.0, 1.0] {
        let hx = cx + sx * 3.4 * u - 1.6 * u;
        rounded(d, [hx, y + 0.8 * u, 3.2 * u, 3.4 * u], 1.6 * u, INK, 128.0);
        rounded(d, [hx + 0.7 * u, y + 1.5 * u, 1.8 * u, 2.0 * u], 0.9 * u, [0.0; 3], 0.0);
        rounded(d, [hx + 0.5 * u, y + 1.3 * u, 2.2 * u, 2.4 * u], 1.1 * u, GOLD, 128.0);
        rounded(d, [hx + 1.0 * u, y + 1.8 * u, 1.2 * u, 1.4 * u], 0.6 * u, DEEP, 128.0);
    }
    // the cup: a rim, the bowl, the stem and the plinth
    rounded(d, [cx - 3.4 * u, y - 0.2 * u, 6.8 * u, 6.0 * u], 2.6 * u, INK, 128.0);
    rounded(d, [cx - 3.0 * u, y, 6.0 * u, 5.6 * u], 2.4 * u, GOLD, 128.0);
    rounded(d, [cx - 1.8 * u, y + 0.6 * u, 1.0 * u, 3.6 * u], 0.5 * u, WHITE, 70.0);
    rounded(d, [cx - 0.8 * u, y + 5.4 * u, 1.6 * u, 2.2 * u], 0.4 * u, DEEP, 128.0);
    rounded(d, [cx - 2.6 * u, y + 7.4 * u, 5.2 * u, 2.4 * u], 0.6 * u, INK, 128.0);
    rounded(d, [cx - 2.3 * u, y + 7.6 * u, 4.6 * u, 2.0 * u], 0.5 * u, GOLD, 128.0);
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
