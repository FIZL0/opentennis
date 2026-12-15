//! F101 (concept K22, option B "Name ribbon"): how a player's name is set in the box it has on a card. Squeeze a
//! little, then wrap, then shrink: a name is narrowed to [`SQUEEZE`] of its width at most; still too wide, it breaks
//! onto two lines at a space; only after that does it get smaller. Names that share a card row (both sides of a
//! board, every player of a stats header) come out one size, the largest that fits the tightest box ([`fit_all`]).
//! Every line is set as the plate tag's lettering ([`super::Style::Plate`]: white words in a near-black outline), so
//! the names, the slot tags and the stat labels read as one style. Drawing only.

use bevy::prelude::*;
use tiny_skia::Pixmap;

use super::{PAD, PLATE_H, Style, menu_art, pixmap_image, tag_size};

/// How narrow a name's words get before it wraps or shrinks instead.
pub const SQUEEZE: f32 = 0.85;
/// The words' cap height in a line ([`PLATE_H`] less the outline either side), disc px.
const CAPS: f32 = PLATE_H - 4.0;

/// A name as set in its box: its lines, each line's height (disc px, outline included, [`PLATE_H`]'s share of it)
/// and how much its words are narrowed (twentieths, [`SQUEEZE`]..1).
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub lines: Vec<String>,
    pub h: f32,
    pub squeeze: f32,
}

/// How wide `line` comes out a [`PLATE_H`]-tall line, outline and edge room included (disc px).
fn width(line: &str) -> f32 {
    tag_size(line, Style::Plate).0[0]
}

/// `name`'s lines and how wide the widest is at [`PLATE_H`]: one line, else broken at the space that leaves the
/// widest line narrowest (None without a space).
fn split(name: &str) -> Option<(Vec<String>, f32)> {
    name.match_indices(' ')
        .map(|(i, _)| {
            let (a, b) = (name[..i].trim(), name[i + 1..].trim());
            (vec![a.to_string(), b.to_string()], width(a).max(width(b)))
        })
        .filter(|(l, _)| l.iter().all(|s| !s.is_empty()))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// `name` set in a box `room` (w, h, disc px), a line no taller than `cap`: one line if it fits narrowed to
/// [`SQUEEZE`] at most; else two lines if they fit so; else whichever of the two comes out bigger once shrunk
/// (two on a tie).
pub fn fit(name: &str, room: [f32; 2], cap: f32) -> Fit {
    let [rw, rh] = room;
    let set = |lines: Vec<String>, w: f32, rows: f32| {
        let h = cap.min(rh / rows);
        // narrowed in twentieths (down), so a HUD's few names make few images
        let need = w * h / PLATE_H;
        let squeeze = ((rw / need * 20.0 + 1e-3).floor() / 20.0).clamp(SQUEEZE, 1.0);
        let h = h * (rw / (need * squeeze)).min(1.0);
        (Fit { lines, h, squeeze }, need * SQUEEZE <= rw + 1e-3)
    };
    let (one, fits) = set(vec![name.to_string()], width(name), 1.0);
    if fits {
        return one;
    }
    match split(name).map(|(lines, w)| set(lines, w, 2.0)) {
        Some((two, _)) if two.h >= one.h => two,
        _ => one,
    }
}

/// Every name set in its own box, all one line height: the largest that the tightest of them allows. Empty names
/// stay empty.
pub fn fit_all(names: &[(&str, [f32; 2])], cap: f32) -> Vec<Fit> {
    let first: Vec<Fit> = names.iter().map(|&(n, room)| fit(n, room, cap)).collect();
    let h = names.iter().zip(&first).filter(|(n, _)| !n.0.is_empty()).map(|(_, f)| f.h).fold(cap, f32::min);
    let mut out: Vec<Fit> = names.iter().map(|&(n, room)| fit(n, room, h)).collect();
    // refitting at that cap can land a hair off it: the smallest, exactly, for all
    let h = out.iter().zip(names).filter(|(_, n)| !n.0.is_empty()).map(|(f, _)| f.h).fold(h, f32::min);
    for f in &mut out {
        f.h = f.h.min(h);
    }
    out
}

/// A share of a cap's height under the baseline for a line with a descender (0 without).
fn tail(line: &str) -> f32 {
    let font = ab_glyph::FontRef::try_from_slice(menu_art::HEAVY).expect("menu font");
    super::tail(&font, line)
}

/// The rows above the first line's words an accent needs, at [`PLATE_H`] (disc px).
fn above(line: &str) -> f32 {
    tag_size(line, Style::Plate).1
}

/// `fit`'s lines as one picture (at `menu_art::art_k()`× its size at [`PLATE_H`] a line), each line `align`ed in the
/// widest's width (0 left, 0.5 centred, 1 right); and its size in disc px as set ([`Fit::h`] a line), with the words'
/// top in it (an accent's rows above).
pub fn image(fit: &Fit, align: f32) -> (Image, [f32; 2], f32) {
    let font = ab_glyph::FontRef::try_from_slice(menu_art::HEAVY).expect("menu font");
    let look = Style::Plate.look();
    let widths: Vec<f32> = fit.lines.iter().map(|l| width(l) * fit.squeeze).collect();
    let w = widths.iter().copied().fold(2.0 * PAD, f32::max);
    let top = fit.lines.first().map_or(0.0, |l| above(l));
    let foot = fit.lines.last().map_or(0.0, |l| (tail(l) * CAPS).ceil());
    let h = top + PLATE_H * fit.lines.len() as f32 + foot;
    let k = menu_art::art_k() as f32;
    let mut out = Pixmap::new((w * k).ceil().max(1.0) as u32, (h * k).ceil().max(1.0) as u32).expect("name pixmap");
    for (i, (line, lw)) in fit.lines.iter().zip(&widths).enumerate() {
        let x = (w - lw) * align;
        // the caps one height on every line: a descender's tail hangs below its line's box
        let cell = PLATE_H + tail(line) * CAPS;
        menu_art::stamp(&mut out, &font, [x + PAD, top + PLATE_H * i as f32, lw - 2.0 * PAD, cell], line, &look);
    }
    let s = fit.h / PLATE_H;
    (pixmap_image(out), [w * s, h * s], top * s)
}

/// Where `fit`'s picture of `size` (its words' top `top` in it) goes in `rect` (640×448 px): `align`ed across it
/// (0 left, 0.5 centred, 1 right), its lines' middle on the rect's.
pub fn place(fit: &Fit, size: [f32; 2], top: f32, rect: [f32; 4], align: f32) -> [f32; 4] {
    let [x, y, w, h] = rect;
    let words = fit.h * fit.lines.len() as f32;
    [x + (w - size[0]) * align, y + (h - words) / 2.0 - top, size[0], size[1]]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A short name stays on one line at full height; a long one narrows to 85 % at most, then wraps at the space
    /// that balances its lines, and only then shrinks; one with no space shrinks on one line.
    #[test]
    fn squeeze_wrap_shrink() {
        let short = fit("Jun", [80.0, 40.0], 18.0);
        assert_eq!((short.lines.len(), short.h, short.squeeze), (1, 18.0, 1.0));
        let w = width("Anastasia Romanova");
        // just too wide: narrowed, still one line
        let f = fit("Anastasia Romanova", [w * 0.9, 40.0], PLATE_H);
        assert!(f.lines.len() == 1 && f.squeeze < 1.0 && f.squeeze >= SQUEEZE && f.h == PLATE_H, "{f:?}");
        // far too wide: two lines, balanced, no smaller than the room's half allows
        let f = fit("Anastasia Romanova", [70.0, 40.0], 18.0);
        assert_eq!(f.lines, ["Anastasia", "Romanova"]);
        assert!(f.h <= 18.0 && f.h > 12.0, "{f:?}");
        let f = fit("Anastasia Maria Romanova", [90.0, 40.0], 18.0);
        assert_eq!(f.lines.len(), 2);
        // every line inside the room
        for f in [fit("Anastasia Romanova", [50.0, 40.0], 18.0), fit("Supercalifragilistic", [50.0, 40.0], 18.0)] {
            let widest = f.lines.iter().map(|l| width(l) * f.h / PLATE_H * f.squeeze).fold(0.0, f32::max);
            assert!(widest <= 50.0 + 1e-3 && f.lines.len() as f32 * f.h <= 40.0 + 1e-3, "{f:?}");
        }
        assert_eq!(fit("Supercalifragilistic", [50.0, 40.0], 18.0).lines.len(), 1);
    }

    /// Two names on one board come out one size: the smaller one's.
    #[test]
    fn one_size() {
        let f = fit_all(&[("Momoko", [80.0, 40.0]), ("Anastasia Romanova", [80.0, 40.0]), ("", [80.0, 40.0])], 18.0);
        assert_eq!(f[0].h, f[1].h);
        assert!(f[1].h <= fit("Anastasia Romanova", [80.0, 40.0], 18.0).h);
        let alone = fit_all(&[("Momoko", [80.0, 40.0])], 18.0);
        assert_eq!(alone[0].h, 18.0);
    }

    /// The picture holds every line at its height; placed, the lines' middle is the rect's.
    #[test]
    fn picture() {
        let f = fit("Anastasia Romanova", [70.0, 40.0], 18.0);
        let (img, size, top) = image(&f, 0.5);
        let k = menu_art::art_k() as f32;
        assert!(img.width() as f32 >= size[0] / f.h * PLATE_H * k - 1.0 && size[1] >= 2.0 * f.h, "{size:?}");
        let r = place(&f, size, top, [100.0, 200.0, 70.0, 40.0], 0.5);
        assert!((r[1] + top + f.h - 220.0).abs() < 1e-3 && (r[0] + r[2] / 2.0 - 135.0).abs() < 1e-3, "{r:?}");
    }
}
