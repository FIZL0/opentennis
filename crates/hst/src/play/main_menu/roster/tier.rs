//! F154a: the strip along the foot of a card's portrait: the character's skill tier (the original select's three
//! grades) in a flat band of its colour, with the play style beside it, or over it where the portrait is narrow.

use super::super::super::challenge::grade_of;
use super::*;

/// The skill tiers' words, fills and ink, by `grade_of`.
const TIERS: [(&str, u32, u32); 3] = [("BEGINNER", 0x2f9e4a, 0xffffff), ("INTERMEDIATE", 0xf2b824, 0x2a2008), ("EXPERT", 0xd8342c, 0xffffff)];
/// The play style's band.
const STYLE_FILL: u32 = 0x4a4458;

/// One band's height and its words' (mockup px).
const ROW: f32 = 17.0;
const WORDS: f32 = 11.0;
/// The portrait well's corner radius (mockup px).
const WELL_R: f32 = 10.0;

/// What the strip says: the play style (whole, and short for a narrow portrait) and the skill tier (`grade_of`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Strip {
    pub style: [&'static str; 2],
    pub tier: Option<usize>,
}

/// Player `p`'s strip in `m` (the card's face): none on Random; no tier for a mod character, one only another machine
/// has included (`remote_mod_name`: its looks here are a stand-in's).
pub(super) fn strip_of(m: &Menu, text: &Text, p: usize) -> Option<Strip> {
    use super::super::frame::{style_of, style_short};
    if m.players[p].random {
        return None;
    }
    let who = m.who(p);
    let tier = match who {
        Who::Disc(ch) if m.remote_mod_name(p).is_none() => Some(usize::from(grade_of(ch as u8))),
        _ => None,
    };
    Some(Strip { style: [STYLE_NAMES[style_of(text, who).min(3)], style_short(text, who)], tier })
}

/// The width a band needs for `words` at their full size.
fn need(d: &Draw, words: &str) -> f32 {
    d.width(words, WORDS * PY) + 12.0 * PX
}

/// Whether the play style and the tier go side by side in a portrait `w` wide: both whole at full size.
fn beside(d: &Draw, s: Strip, w: f32) -> bool {
    s.tier.is_some_and(|t| need(d, TIERS[t].0).max(need(d, &s.style[0].to_uppercase())) <= w / 2.0)
}

/// The strip's height in a portrait `w` wide: the room the character gives up over it.
pub(super) fn height(d: &Draw, s: Option<Strip>, w: f32) -> f32 {
    s.map_or(0.0, |s| if s.tier.is_some() && !beside(d, s, w) { 2.0 * ROW * PY } else { ROW * PY })
}

/// The strip flush along the foot of the portrait well `[x, y, w, h]`.
pub(super) fn draw(d: &mut Draw, s: Option<Strip>, [x, y, w, h]: [f32; 4]) {
    let Some(s) = s else { return };
    let row = ROW * PY;
    let foot = y + h - row;
    let r = WELL_R * PX;
    match s.tier {
        None => style_band(d, s, [x, foot, w, row], [r, r]),
        Some(t) if beside(d, s, w) => {
            style_band(d, s, [x, foot, w / 2.0, row], [0.0, r]);
            tier_band(d, t, [x + w / 2.0, foot, w / 2.0, row], [r, 0.0]);
        }
        Some(t) => {
            style_band(d, s, [x, foot - row, w, row], [0.0; 2]);
            tier_band(d, t, [x, foot, w, row], [r, r]);
        }
    }
}

fn style_band(d: &mut Draw, s: Strip, b: [f32; 4], corners: [f32; 2]) {
    let [whole, short] = s.style.map(str::to_uppercase);
    band(d, if need(d, &whole) <= b[2] { &whole } else { &short }, b, corners, STYLE_FILL, 0xffffff);
}

fn tier_band(d: &mut Draw, t: usize, b: [f32; 4], corners: [f32; 2]) {
    let (words, fill, ink) = TIERS[t];
    band(d, words, b, corners, fill, ink);
}

/// One flat band `[x, y, w, h]`, its foot's right and left corners rounded with the well's, `words` in its middle.
fn band(d: &mut Draw, words: &str, [x, y, w, h]: [f32; 4], [right, left]: [f32; 2], fill: u32, ink: u32) {
    d.q(Tex::Solid, [0.0; 4], [x, y, w, h], hex(fill), 128.0);
    d.out.last_mut().unwrap().round = [0.0, 0.0, right, left];
    let size = WORDS * PY;
    d.label(words, x + w / 2.0, y + (h - size) / 2.0, size, w - 6.0 * PX, hex(ink));
}

#[cfg(test)]
#[path = "tier_tests.rs"]
mod tests;
