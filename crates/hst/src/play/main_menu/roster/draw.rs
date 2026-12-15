//! Draw helpers of the character select: cut, rounded and dashed boxes, chips and key hints.

#[allow(unused_imports)]
use super::*;

/// B426: the quads from `from` on cut off at `foot` (down the menu's units), their pictures with them; the corners
/// on the cut square.
pub(in crate::play::main_menu) fn cut(d: &mut Draw, from: usize, foot: f32) {
    let mut rest = d.out.split_off(from);
    rest.retain_mut(|q| {
        let [_, y, _, h] = q.dst;
        if y + h <= foot {
            return true;
        }
        let keep = foot - y;
        if keep <= 0.0 {
            return false;
        }
        q.src[3] *= keep / h;
        q.dst[3] = keep;
        q.round[2] = 0.0;
        q.round[3] = 0.0;
        true
    });
    d.out.append(&mut rest);
}

/// A box `[x, y, w, h]` filled `rgb`, its corners rounded `r` mockup px.
pub(in crate::play::main_menu) fn rounded(d: &mut Draw, rect: [f32; 4], r: f32, rgb: [f32; 3], alpha: f32) {
    d.q(Tex::Solid, [0.0; 4], rect, rgb, alpha);
    d.out.last_mut().unwrap().round = [r * PX; 4];
}

/// A box with a `t`-px rim in `rim` round a `fill`, corners `r` px.
pub(in crate::play::main_menu) fn ringed(d: &mut Draw, [x, y, w, h]: [f32; 4], r: f32, t: f32, rim: [f32; 3], fill: [f32; 3]) {
    rounded(d, [x, y, w, h], r, rim, 128.0);
    rounded(d, [x + t * PX, y + t * PY, w - 2.0 * t * PX, h - 2.0 * t * PY], (r - t).max(0.0), fill, 128.0);
}

/// A dashed `t`-px rim round a box with `r`-px corners on a `fill` box: a computer player's column. The corners are
/// whole arcs; each side's dashes are spread to end flush with them.
pub(in crate::play::main_menu) fn dashed(d: &mut Draw, [x, y, w, h]: [f32; 4], r: f32, t: f32, rgb: [f32; 3], fill: [f32; 3]) {
    let (dash, gap) = (10.0, 6.0);
    // the whole rim, rounded like a solid card's, then the gaps cut out of its straight runs in the fill (a corner
    // drawn on its own can't: the UI clamps a radius to half its box)
    rounded(d, [x, y, w, h], r, rgb, 128.0);
    d.out.last_mut().unwrap().rim = t * PX;
    // one unit past the rim inside, the fill under it either way
    let (tx, ty) = ((t + 1.0) * PX, (t + 1.0) * PY);
    // the gaps along a side between `r` and `len - r` (`k` units to the axis'), dashes at both ends
    let run = |d: &mut Draw, len: f32, k: f32, at: &dyn Fn(f32, f32) -> [[f32; 4]; 2]| {
        let span = len - 2.0 * r * k;
        let n = ((span - dash * k) / ((dash + gap) * k)).floor().max(0.0);
        if n < 1.0 {
            return;
        }
        let g = (span - (n + 1.0) * dash * k) / n;
        for i in 0..n as usize {
            for rect in at(r * k + dash * k + (dash * k + g) * i as f32, g) {
                d.q(Tex::Solid, [0.0; 4], rect, fill, 128.0);
            }
        }
    };
    run(d, w, PX, &|s, l| [[x + s, y, l, ty], [x + s, y + h - ty, l, ty]]);
    run(d, h, PY, &|s, l| [[x, y + s, tx, l], [x + w - tx, y + s, tx, l]]);
}

/// `s` cut to fit `max` wide at `size`, "..." where it was cut.
pub(in crate::play::main_menu) fn ellipsis(d: &Draw, s: &str, size: f32, max: f32) -> String {
    if d.width(s, size) <= max {
        return s.to_string();
    }
    let mut cut: String = s.to_string();
    while !cut.is_empty() && d.width(&format!("{}...", cut.trim_end()), size) > max {
        cut.pop();
    }
    format!("{}...", cut.trim_end())
}

/// A button's name as a small chip in `rgb` with dark words (the legend's L1 / R1, Q / E, Select…), `h` high from
/// `[x, y]`; its width.
pub(in crate::play::main_menu) fn chip(d: &mut Draw, s: &str, [x, y]: [f32; 2], h: f32, rgb: [f32; 3]) -> f32 {
    let size = h * 0.72;
    let w = d.width(s, size) + 8.0 * PX;
    rounded(d, [x, y, w, h], 5.0, rgb, 128.0);
    d.centred(s, x + w / 2.0, y + (h - size) / 2.0, size, hex(BG));
    w
}

/// The width of a [`chip`] for `s`.
pub(in crate::play::main_menu) fn chip_w(d: &Draw, s: &str, h: f32) -> f32 {
    d.width(s, h * 0.72) + 8.0 * PX
}

/// Pad `dev`'s art for button `b`, `h` high from `[x, y]`, or the keyboard's key `name` as a [`chip`]; its width.
pub(in crate::play::main_menu) fn key(d: &mut Draw, dev: Option<Entity>, b: GamepadButton, name: &str, [x, y]: [f32; 2], h: f32) -> f32 {
    match (dev, legend::button_glyph(b)) {
        (Some(e), Some(i)) => {
            let style = legend::dev_style(Some(e));
            let w = h * legend::glyph_aspect(style, i);
            d.q(Tex::Glyph(style, i), [0.0; 4], [x, y, w, h], WHITE, 128.0);
            w
        }
        // B1084: the keyboard's seat on a touch screen is the touch screen's: no key caps there
        _ if super::super::title_bar::taps_only() => 0.0,
        _ => chip(d, name, [x, y], h, WHITE),
    }
}

/// The width of a [`key`].
pub(in crate::play::main_menu) fn key_w(d: &Draw, dev: Option<Entity>, b: GamepadButton, name: &str, h: f32) -> f32 {
    match (dev, legend::button_glyph(b)) {
        (Some(e), Some(i)) => h * legend::glyph_aspect(legend::dev_style(Some(e)), i),
        (_, _) if name.is_empty() || super::super::title_bar::taps_only() => 0.0,
        _ => chip_w(d, name, h),
    }
}

/// A solid triangle in `[x, y, w, h]` pointing down (else up), as thin rows.
pub(in crate::play::main_menu) fn triangle(d: &mut Draw, [x, y, w, h]: [f32; 4], down: bool, rgb: [f32; 3]) {
    let n = 8;
    let rh = h / n as f32;
    for i in 0..n {
        // row `i` from the top: widest at the base
        let k = if down { n - i } else { i + 1 } as f32 / n as f32;
        let rw = w * k;
        d.q(Tex::Solid, [0.0; 4], [x + (w - rw) / 2.0, y + rh * i as f32, rw, rh], rgb, 128.0);
    }
}
