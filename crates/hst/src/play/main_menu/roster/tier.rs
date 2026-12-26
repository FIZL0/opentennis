//! F154a: the strip along the foot of a card's portrait: the character's skill tier (the original select's three
//! grades) in a flat band of its colour, with the play style beside it, or over it where the portrait is narrow.

use super::super::super::challenge::grade_of;
use super::*;

/// The skill tiers' words, fills and ink, by `grade_of`.
const TIERS: [(&str, u32, u32); 3] = [("BEGINNER", 0x2f9e4a, 0xffffff), ("INTERMEDIATE", 0xf2b824, 0x2a2008), ("EXPERT", 0xd8342c, 0xffffff)];
/// The tiers in three letters, on the slim strip.
const MINI: [&str; 3] = ["BEG", "INT", "EXP"];
/// The play styles in a word, where the whole name doesn't fit.
const STYLES: [&str; 4] = ["All-round", "Baseline", "Net", "Big Server"];
/// The play style's band.
const STYLE_FILL: u32 = 0x4a4458;

/// One band's height and its words' (mockup px).
const ROW: f32 = 17.0;
const WORDS: f32 = 11.0;
const MINI_WORDS: f32 = 10.0;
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
    use super::super::frame::style_of;
    if m.players[p].random {
        return None;
    }
    let who = m.who(p);
    let tier = match who {
        Who::Disc(ch) if m.remote_mod_name(p).is_none() => Some(usize::from(grade_of(ch as u8))),
        _ => None,
    };
    let style = style_of(text, who).min(3);
    Some(Strip { style: [STYLE_NAMES[style], STYLES[style]], tier })
}

/// The width a band needs for `words` at their full size.
fn need(d: &Draw, words: &str) -> f32 {
    d.width(words, WORDS * PY) + 12.0 * PX
}

/// The width of the widest tier beside the widest of the play styles `styles`.
fn widest_pair(d: &Draw, styles: &[&str; 4]) -> f32 {
    let widest = |l: &mut dyn Iterator<Item = &str>| l.map(|x| need(d, &x.to_uppercase())).fold(0.0, f32::max);
    widest(&mut TIERS.iter().map(|t| t.0)) + widest(&mut styles.iter().copied())
}

/// The play style's words in a portrait `w` wide: whole, or in a word where some character's whole one wouldn't fit
/// beside its tier, so cards of one size read alike.
fn style_words(d: &Draw, s: Strip, w: f32) -> String {
    s.style[usize::from(widest_pair(d, &STYLE_NAMES) > w)].to_uppercase()
}

/// The play style's band's width where it and the tier go side by side in a portrait `w` wide, both at full size:
/// half, or its words' share where they don't fit in halves. None: one over the other, on every portrait too narrow
/// for the widest pair.
fn beside(d: &Draw, s: Strip, w: f32) -> Option<f32> {
    let tier = need(d, TIERS[s.tier?].0);
    if widest_pair(d, &STYLES) > w {
        return None;
    }
    let style = need(d, &style_words(d, s, w));
    Some(if style.max(tier) <= w / 2.0 { w / 2.0 } else { w * style / (style + tier) })
}

/// The strip's height in a portrait `w` wide: the room the character gives up over it.
pub(super) fn height(d: &Draw, s: Option<Strip>, w: f32) -> f32 {
    s.map_or(0.0, |s| if s.tier.is_some() && beside(d, s, w).is_none() { 2.0 * ROW * PY } else { ROW * PY })
}

/// The strip flush along the foot of the portrait well `[x, y, w, h]`.
pub(super) fn draw(d: &mut Draw, s: Option<Strip>, [x, y, w, h]: [f32; 4]) {
    let Some(s) = s else { return };
    let row = ROW * PY;
    let foot = y + h - row;
    let r = WELL_R * PX;
    let style = style_words(d, s, w);
    match s.tier {
        None => style_band(d, &style, [x, foot, w, row], [r, r]),
        Some(t) => match beside(d, s, w) {
            Some(sw) => {
                style_band(d, &style, [x, foot, sw, row], [0.0, r]);
                tier_band(d, t, [x + sw, foot, w - sw, row], [r, 0.0]);
            }
            None => {
                style_band(d, &style, [x, foot - row, w, row], [0.0; 2]);
                tier_band(d, t, [x, foot, w, row], [r, r]);
            }
        },
    }
}

fn style_band(d: &mut Draw, words: &str, b: [f32; 4], corners: [f32; 2]) {
    band(d, words, b, corners, STYLE_FILL, 0xffffff);
}

fn tier_band(d: &mut Draw, t: usize, b: [f32; 4], corners: [f32; 2]) {
    let (words, fill, ink) = TIERS[t];
    band(d, words, b, corners, fill, ink);
}

/// F154c: the slim strip's tier pill's size, one for the three tiers.
pub(super) fn mini_size(d: &Draw) -> (f32, f32) {
    let w = MINI.iter().map(|t| d.width(t, MINI_WORDS * PY)).fold(0.0, f32::max);
    (w + 8.0 * PX, 14.0 * PY)
}

/// F154c: tier `t`'s pill in `[x, y, w, h]`.
pub(super) fn mini(d: &mut Draw, t: usize, b @ [x, y, w, h]: [f32; 4]) {
    let (_, fill, ink) = TIERS[t];
    rounded(d, b, 4.0, hex(fill), 128.0);
    let size = MINI_WORDS * PY;
    d.label(MINI[t], x + w / 2.0, y + (h - size) / 2.0, size, w - 4.0 * PX, hex(ink));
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
