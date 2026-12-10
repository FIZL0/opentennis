//! F125 (ours, concept K29, layout 1): the pause screen's match conditions, drawn in the court banner's lettering:
//! the court banner (the court's name in gold over a white rule, its surface in cyan and its speed and bounce meters
//! on a dark strip), the "Match conditions" chips (a cream chip per changed setting, an orange one per Offbeat rule;
//! "Standard rules" when nothing is changed) and the top bar's match length ("1 Set" in gold, "4 Games" in cyan). Each
//! is one image on clear ground, its size in disc px; the pause screen (`menu.rs`) places them. Drawing only.

use bevy::prelude::*;
use tiny_skia::{Color as SkColor, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point, SpreadMode, Transform};

use super::menu_art::{self, Look};

/// The banner's gold: light at the top of the caps, deep at their foot, a dark brown outline and drop shadow.
const GOLD_TOP: [u8; 3] = [0xff, 0xf3, 0xc8];
const GOLD_FOOT: [u8; 3] = [0xd9, 0x9a, 0x2a];
const GOLD_EDGE: [u8; 3] = [0x3a, 0x2a, 0x10];
const GOLD_SHADOW: [u8; 3] = [0x1c, 0x14, 0x0a];
/// The surface's cyan and its dark outline.
const CYAN: [u8; 3] = [0x2f, 0xc6, 0xff];
const CYAN_EDGE: [u8; 3] = [0x06, 0x20, 0x33];
/// A changed setting's chip (cream, brown words) and an Offbeat rule's (orange, white ring and words).
const CREAM: [u8; 3] = [0xe7, 0xdc, 0xc0];
const BROWN: [u8; 3] = [0x3b, 0x2f, 0x1d];
const ORANGE: [u8; 3] = [0xff, 0x8a, 0x1f];
/// A meter's ball: lit, its shade and its dark ring; an empty one's.
const BALL: [u8; 3] = [0xe4, 0xf0, 0x30];
const BALL_SHADE: [u8; 3] = [0x8f, 0xa2, 0x0c];
const BALL_RING: [u8; 3] = [0x2d, 0x2f, 0x2b];
const EMPTY: [u8; 3] = [0x55, 0x58, 0x52];

/// The banner in disc px: the name's cell height and outline, the rule's gap and height, the strip's height, padding
/// and the surface's cell, a meter's label cap, ball and gaps.
const NAME_H: f32 = 22.0;
const NAME_EDGE: f32 = 1.0;
const RULE_GAP: f32 = 3.0;
const RULE_H: f32 = 1.2;
const STRIP_GAP: f32 = 2.0;
const STRIP_H: f32 = 24.0;
const STRIP_PAD: f32 = 5.0;
const SURF_H: f32 = 14.0;
const SURF_EDGE: f32 = 0.8;
const METER_LABEL_H: f32 = 9.0;
const BALL_D: f32 = 13.0;
const BALL_GAP: f32 = 2.0;
/// F134a: the strip's ground (black at this alpha) and its corners' radius.
const STRIP_ALPHA: u8 = 150;
const STRIP_R: f32 = 4.0;
const GROUP_GAP: f32 = 8.0;
/// The meters' most balls.
pub const METER_MAX: u8 = 4;

/// The chips in disc px: the heading's cell, a chip's height, the gaps between chips and rows, under the heading.
const HEAD_H: f32 = 13.0;
pub const CHIP_H: f32 = 19.0;
const CHIP_GAP: [f32; 2] = [4.0, 4.0];
const HEAD_GAP: f32 = 4.0;
/// The heading's outline.
const HEAD_EDGE: f32 = 0.8;
const HEADING: &str = "Match conditions";
/// The one chip when nothing is changed.
pub const STANDARD: &str = "Standard rules";

/// The top bar's match length: the words' cell and outline, the gap between sets and games.
const LENGTH_EDGE: f32 = 1.2;
const LENGTH_GAP: f32 = 8.0;

fn font() -> ab_glyph::FontRef<'static> {
    ab_glyph::FontRef::try_from_slice(menu_art::HEAVY).expect("menu font")
}

fn gold(ew: f32) -> Look {
    Look { top: GOLD_TOP, bottom: GOLD_FOOT, edge: GOLD_EDGE, ring: GOLD_EDGE, ew, rw: 0.0, slant: 0.0 }
}

fn cyan(ew: f32) -> Look {
    Look { top: CYAN, bottom: CYAN, edge: CYAN_EDGE, ring: CYAN_EDGE, ew, rw: 0.0, slant: 0.0 }
}

fn flat(c: [u8; 3]) -> Look {
    Look { top: c, bottom: c, edge: c, ring: c, ew: 0.0, rw: 0.0, slant: 0.0 }
}

/// How wide `words` come out stamped in a cell `h` disc px tall with an `ew` outline (`menu_art::stamp`: the caps, and
/// a descender's tail, fill the height inside the outline).
fn width(font: &ab_glyph::FontRef, words: &str, h: f32, ew: f32) -> f32 {
    let (Some(path), Some(caps)) = (menu_art::text_path(font, words), menu_art::text_path(font, "H")) else { return 0.0 };
    let b = path.bounds();
    let tail = if words.contains(['g', 'j', 'p', 'q', 'y']) { b.bottom().max(0.0) } else { 0.0 };
    b.width() * (h - 2.0 * ew) / (-caps.bounds().top() + tail) + 2.0 * ew
}

/// `words` with their left end at `x`, `w` wide at most (squeezed past that), with a drop shadow `drop` px under them
/// when it's not 0.
fn words(out: &mut Pixmap, font: &ab_glyph::FontRef, [x, y, w, h]: [f32; 4], s: &str, l: &Look, drop: f32) {
    let cell = [x, y, width(font, s, h, l.ew).min(w), h];
    if drop > 0.0 {
        let shadow = Look { top: GOLD_SHADOW, bottom: GOLD_SHADOW, edge: GOLD_SHADOW, ring: GOLD_SHADOW, ..*l };
        menu_art::stamp(out, font, [cell[0], cell[1] + drop, cell[2], cell[3]], s, &shadow);
    }
    menu_art::stamp(out, font, cell, s, l);
}

fn pixmap(w: f32, h: f32) -> (Pixmap, f32) {
    let k = menu_art::art_k() as f32;
    (Pixmap::new((w * k).ceil().max(1.0) as u32, (h * k).ceil().max(1.0) as u32).expect("conditions pixmap"), k)
}

fn image(out: Pixmap) -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let size = Extent3d { width: out.width(), height: out.height(), depth_or_array_layers: 1 };
    Image::new(size, TextureDimension::D2, menu_art::unpremultiply(out), TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::RENDER_WORLD)
}

fn circle(cx: f32, cy: f32, r: f32) -> tiny_skia::Path {
    PathBuilder::from_circle(cx, cy, r).expect("circle")
}

/// A meter's width: its label, then `METER_MAX` balls.
fn meter_w(font: &ab_glyph::FontRef, label: &str) -> f32 {
    width(font, label, METER_LABEL_H, 0.0) + 3.0 + METER_MAX as f32 * BALL_D + (METER_MAX - 1) as f32 * BALL_GAP
}

/// One meter from `x` on the strip's middle `cy`: its label in white, then `n` lit balls of [`METER_MAX`].
fn meter(out: &mut Pixmap, font: &ab_glyph::FontRef, k: f32, x: f32, cy: f32, label: &str, n: u8) {
    let lw = width(font, label, METER_LABEL_H, 0.0);
    menu_art::stamp(out, font, [x, cy - METER_LABEL_H / 2.0, lw, METER_LABEL_H], label, &flat([255; 3]));
    let id = Transform::identity();
    for b in 0..METER_MAX {
        let bx = x + lw + 3.0 + b as f32 * (BALL_D + BALL_GAP) + BALL_D / 2.0;
        let r = BALL_D / 2.0;
        menu_art::fill_rgb(out, &circle(bx * k, cy * k, r * k), BALL_RING, id);
        let inner = circle(bx * k, cy * k, (r - 0.9) * k);
        if b < n {
            let mut paint = Paint { anti_alias: true, ..Paint::default() };
            let c = |c: [u8; 3]| SkColor::from_rgba8(c[0], c[1], c[2], 255);
            paint.shader = tiny_skia::RadialGradient::new(Point::from_xy((bx - r * 0.3) * k, (cy - r * 0.4) * k), Point::from_xy(bx * k, cy * k), r * k, vec![GradientStop::new(0.0, c([0xfb, 0xff, 0x9a])), GradientStop::new(0.5, c(BALL)), GradientStop::new(1.0, c(BALL_SHADE))], SpreadMode::Pad, id)
                .expect("ball gradient");
            out.fill_path(&inner, &paint, FillRule::Winding, id, None);
        } else {
            menu_art::fill_rgb(out, &inner, EMPTY, id);
        }
    }
}

/// The court banner, no wider than `max_w` (a long name is squeezed): the court's `name` in gold, a white rule under
/// it, and on a dark strip as wide as the banner its `surface` in cyan at the left and the speed and bounce meters
/// (`meters`: speed, bounce, of [`METER_MAX`]) ending at the right edge (F134a); a court with no surface known (none)
/// shows the name and rule alone. The image and its size.
pub fn court_banner(name: &str, surface: Option<(&str, [u8; 2])>, max_w: f32) -> (Image, [f32; 2]) {
    let font = font();
    let name_w = width(&font, name, NAME_H, NAME_EDGE).min(max_w);
    let labels = ["Speed", "Bounce"];
    let strip_w = surface.map(|(s, _)| {
        let surf = width(&font, s, SURF_H, SURF_EDGE);
        (STRIP_PAD * 2.0 + surf + GROUP_GAP + meter_w(&font, labels[0]) + GROUP_GAP + meter_w(&font, labels[1])).min(max_w)
    });
    let w = name_w.max(strip_w.unwrap_or(0.0)).max(1.0);
    let rule_y = NAME_H + 1.0 + RULE_GAP;
    let strip_y = rule_y + RULE_H + STRIP_GAP;
    let h = if surface.is_some() { strip_y + STRIP_H } else { rule_y + RULE_H };
    let (mut out, k) = pixmap(w, h);
    words(&mut out, &font, [0.0, 0.0, max_w, NAME_H], name, &gold(NAME_EDGE), 1.0);
    // the rule: white, fading out at both ends
    let mut paint = Paint { anti_alias: true, ..Paint::default() };
    let (white, clear) = (SkColor::from_rgba8(255, 255, 255, 255), SkColor::from_rgba8(255, 255, 255, 0));
    paint.shader = LinearGradient::new(Point::from_xy(0.0, 0.0), Point::from_xy(w * k, 0.0), vec![GradientStop::new(0.0, clear), GradientStop::new(0.06, white), GradientStop::new(0.9, white), GradientStop::new(1.0, clear)], SpreadMode::Pad, Transform::identity()).expect("rule gradient");
    if let Some(rect) = tiny_skia::Rect::from_xywh(0.0, rule_y * k, w * k, RULE_H * k) {
        out.fill_rect(rect, &paint, Transform::identity(), None);
    }
    if let Some((surf, [speed, bounce])) = surface {
        // F134a: one clean rounded strip the banner's width, the meters ending at its right edge
        let mut ground = Paint { anti_alias: true, ..Paint::default() };
        ground.set_color_rgba8(0, 0, 0, STRIP_ALPHA);
        out.fill_path(&menu_art::rounded(0.0, strip_y * k, w * k, (strip_y + STRIP_H) * k, STRIP_R * k), &ground, FillRule::Winding, Transform::identity(), None);
        let cy = strip_y + STRIP_H / 2.0;
        let meters = meter_w(&font, labels[0]) + GROUP_GAP + meter_w(&font, labels[1]);
        let room = w - STRIP_PAD * 2.0 - GROUP_GAP - meters;
        words(&mut out, &font, [STRIP_PAD, cy - SURF_H / 2.0, room.max(8.0), SURF_H], surf, &cyan(SURF_EDGE), 0.0);
        let mut x = w - STRIP_PAD - meters;
        for (label, n) in labels.into_iter().zip([speed, bounce]) {
            meter(&mut out, &font, k, x, cy, label, n.min(METER_MAX));
            x += meter_w(&font, label) + GROUP_GAP;
        }
    }
    (image(out), [w, h])
}

/// Where the heading (item 0) and each chip go in rows no wider than `max_w`, a chip never split or dropped: each
/// item's [x, y, w] from the top left (the heading on a line of its own, `HEAD_H` high; a chip row `CHIP_H`), and the
/// size of it all.
pub fn chip_flow(head_w: f32, widths: &[f32], max_w: f32) -> (Vec<[f32; 3]>, [f32; 2]) {
    let mut out = vec![[0.0, 0.0, head_w]];
    let (mut x, mut y, mut right) = (0.0f32, HEAD_H + HEAD_GAP, head_w);
    for &w in widths {
        if x > 0.0 && x + w > max_w {
            (x, y) = (0.0, y + CHIP_H + CHIP_GAP[1]);
        }
        out.push([x, y, w]);
        right = right.max(x + w);
        x += w + CHIP_GAP[0];
    }
    (out, [right, y + CHIP_H])
}

/// "Match conditions" in gold over a chip per `(words, offbeat)`: an Offbeat rule's orange with a white ring and
/// white words, the rest cream with brown words, wrapping into rows no wider than `max_w`. The image and its size.
pub fn condition_chips(chips: &[(String, bool)], max_w: f32) -> (Image, [f32; 2]) {
    let font = font();
    let side = CHIP_H * 0.5;
    let th = CHIP_H * 0.5 - 1.0;
    let cell = |c: &str| th * (1.0 + if c.contains(['g', 'j', 'p', 'q', 'y']) { 0.3 } else { 0.0 });
    let head_w = width(&font, HEADING, HEAD_H, HEAD_EDGE);
    let widths: Vec<f32> = chips.iter().map(|(c, _)| width(&font, c, cell(c), 0.0) + 2.0 * side).collect();
    let (at, [w, h]) = chip_flow(head_w, &widths, max_w);
    let (mut out, k) = pixmap(w, h);
    let id = Transform::identity();
    menu_art::stamp(&mut out, &font, [0.0, 0.0, head_w, HEAD_H], HEADING, &Look { top: GOLD_TOP, bottom: GOLD_FOOT, edge: GOLD_EDGE, ring: GOLD_EDGE, ew: HEAD_EDGE, rw: 0.0, slant: 0.0 });
    for ((c, offbeat), &[x, y, cw]) in chips.iter().zip(&at[1..]) {
        let (fill, ink) = if *offbeat { (ORANGE, [255; 3]) } else { (CREAM, BROWN) };
        let pill = |inset: f32| menu_art::rounded((x + inset) * k, (y + inset) * k, (x + cw - inset) * k, (y + CHIP_H - inset) * k, (CHIP_H / 2.0 - inset) * k);
        if *offbeat {
            menu_art::fill_rgb(&mut out, &pill(0.0), [255; 3], id);
            menu_art::fill_rgb(&mut out, &pill(1.0), fill, id);
        } else {
            menu_art::fill_rgb(&mut out, &pill(0.0), fill, id);
        }
        menu_art::stamp(&mut out, &font, [x + side, y + (CHIP_H - th) / 2.0, cw - 2.0 * side, cell(c)], c, &flat(ink));
    }
    (image(out), [w, h])
}

/// The top bar's match length, `h` disc px tall: `sets` ("1 Set") in the banner's gold, `games` ("4 Games") in its
/// cyan, both dark-outlined, a gap between. The image and its size.
pub fn match_length(sets: &str, games: &str, h: f32) -> (Image, [f32; 2]) {
    let font = font();
    let (sw, gw) = (width(&font, sets, h, LENGTH_EDGE), width(&font, games, h, LENGTH_EDGE));
    let w = sw + LENGTH_GAP + gw;
    let (mut out, _) = pixmap(w, h + 1.0);
    words(&mut out, &font, [0.0, 0.0, sw, h], sets, &gold(LENGTH_EDGE), 1.0);
    let cyan_look = cyan(LENGTH_EDGE);
    menu_art::stamp(&mut out, &font, [sw + LENGTH_GAP, 1.0, gw, h], games, &Look { top: GOLD_SHADOW, bottom: GOLD_SHADOW, edge: GOLD_SHADOW, ring: GOLD_SHADOW, ..cyan_look });
    menu_art::stamp(&mut out, &font, [sw + LENGTH_GAP, 0.0, gw, h], games, &cyan_look);
    (image(out), [w, h + 1.0])
}

/// The match length's words: "1 Set" / "3 Sets" (sets played) and "1 Game" / "4 Games" (games a set).
pub fn length_words(sets: i32, games: i32) -> (String, String) {
    let s = |n: i32, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    (s(sets, "Set", "Sets"), s(games, "Game", "Games"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pause dialog's width, the banner's widest there.
    const BOX: f32 = 320.0;

    /// The heading sits on its own line; chips flow under it in rows no wider than allowed, each whole and in order.
    #[test]
    fn chips_wrap_under_the_heading() {
        let (at, [w, h]) = chip_flow(50.0, &[60.0, 40.0, 40.0], 110.0);
        let y0 = HEAD_H + HEAD_GAP;
        assert_eq!(at.iter().map(|a| a[1]).collect::<Vec<_>>(), vec![0.0, y0, y0, y0 + CHIP_H + CHIP_GAP[1]]);
        assert_eq!((at[2][0], at[3][0]), (64.0, 0.0));
        assert_eq!((w, h), (104.0, y0 + 2.0 * CHIP_H + CHIP_GAP[1]));
        // one chip wider than the room still gets a row of its own, never dropped
        let (at, _) = chip_flow(50.0, &[200.0, 10.0], 110.0);
        assert_eq!((at[1][1], at[2][1]), (y0, y0 + CHIP_H + CHIP_GAP[1]));
    }

    /// Singular and plural as the old top bar said them, the count first.
    #[test]
    fn length_words_count() {
        assert_eq!(length_words(1, 4), ("1 Set".into(), "4 Games".into()));
        assert_eq!(length_words(3, 1), ("3 Sets".into(), "1 Game".into()));
    }

    /// The banner keeps to its widest and is taller with a surface strip than without.
    #[test]
    fn banner_fits() {
        let (_, [w, h]) = court_banner("A Very Long Court Name That Goes On And On", Some(("Hard Court", [3, 4])), 200.0);
        assert!(w <= 200.0 + 0.01, "{w}");
        let (_, [_, bare]) = court_banner("Court", None, 200.0);
        assert!(h > bare, "{h} {bare}");
    }

    /// F134a: under a name wider than the strip needs, the strip still runs the banner's width and the last meter ball
    /// (lit, yellow-green) sits by its right edge.
    #[test]
    fn meters_reach_the_right_edge() {
        let (img, [w, _]) = court_banner("Aloha Beach Tennis Court Long", Some(("Clay Court", [2, 4])), BOX);
        let (iw, ih) = (img.width() as usize, img.height() as usize);
        let px = |x: usize, y: usize| &img.data.as_ref().unwrap()[(y * iw + x) * 4..][..4];
        let k = iw as f32 / w;
        let cy = ih - (STRIP_H / 2.0 * k) as usize;
        assert!(px(iw - 1 - (STRIP_R * k) as usize, ih - 2)[3] > 100, "the strip to the right edge");
        let ball = px(iw - 1 - ((STRIP_PAD + BALL_D / 2.0) * k) as usize, cy);
        assert!(ball[0] > 150 && ball[1] > 150 && ball[2] < 120, "the last ball at the right edge: {ball:?}");
    }
}
