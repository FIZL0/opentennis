//! Headings, the seat band, tags, the off-view peeks and the "get more" link.

#[allow(unused_imports)]
use super::*;

/// B423: what's off `v`'s view with `cols` tiles a row: above, the sections with lines over the top; below, the
/// tiles not wholly on view and the sections whose headings are past it (the next ones, not the one going on), in order.
pub(in crate::play::main_menu) fn off_view(v: &View, cols: usize) -> (Vec<usize>, usize, Vec<usize>) {
    let mut above: Vec<usize> = Vec::new();
    for &l in &v.lines[..v.top] {
        let (Line::Head(s) | Line::Tiles(s, _)) = l;
        if above.last() != Some(&s) {
            above.push(s);
        }
    }
    let below = v.lines[v.end..].iter().filter_map(|&l| if let Line::Head(s) = l { Some(s) } else { None }).collect();
    let more = v.lines[v.end..].iter().map(|&l| if let Line::Tiles(s, i) = l { v.secs[s].cells[i..].len().min(cols) } else { 0 }).sum();
    (above, more, below)
}

/// `lead` and `names` joined by commas in `max` wide at `size`: as many as fit whole, then "+n" for the rest; with
/// none fitting, `lead` alone ("84 more", a bare "+4" says nothing).
pub(super) fn fit_names(d: &Draw, lead: &str, names: &[&str], size: f32, max: f32) -> String {
    let join = |k: usize| {
        let mut s = format!("{lead}{}", names[..k].join(", "));
        if k < names.len() {
            s += &format!("{}+{}", if k > 0 { ", " } else { "" }, names.len() - k);
        }
        s
    };
    let k = (1..=names.len()).rev().find(|&k| d.width(&join(k), size) <= max).unwrap_or(0);
    let s = if k == 0 && !lead.is_empty() { lead.trim_end_matches(": ").to_string() } else { join(k) };
    if d.width(&s, size) <= max { s } else { ellipsis(d, &join(names.len().min(1)), size, max) }
}

/// The grid's fade at a cut edge, and the more pill's height (px).
pub(super) const PEEK_FADE: f32 = 30.0;

pub(super) const PEEK_PILL: f32 = 20.0;

/// B423: player `p`'s grid `[x, y, w, h]` (`v` as scrolled, `cols` tiles a row) with lines off view: that edge fades
/// into the card's tint and a pill over it says what's there: `▼ 12 more: Golf, Mods` centred at the foot (the sections
/// still to come, as many as fit, then `+n`), `▲ Favorites` at the top's right (clear of a heading's name). A tap on it
/// scrolls a page that way.
pub(super) fn peek(d: &mut Draw, v: &View, cols: usize, s: &Seat, [x, y, w, h]: [f32; 4], p: usize) {
    let (above, more, below) = off_view(v, cols);
    let fh = PEEK_FADE * PY;
    let strips = 10;
    let fade = |d: &mut Draw, top: bool| {
        for i in 0..strips {
            let sh = fh / strips as f32;
            // the edge itself all but hidden, clear by `fh` in
            let a = 118.0 * (1.0 - i as f32 / strips as f32);
            let sy = if top { y + sh * i as f32 } else { y + h - sh * (i + 1) as f32 };
            d.q(Tex::Solid, [0.0; 4], [x, sy, w, sh], s.bg, a);
        }
    };
    let names = |list: &[usize]| list.iter().map(|&k| v.secs[k].name.as_str()).collect::<Vec<_>>();
    let ph = PEEK_PILL * PY;
    let size = 12.0 * PY;
    let pill = |d: &mut Draw, head: &str, list: &[&str], down: bool| {
        let tri = 8.0 * PX;
        let lead = tri + 6.0 * PX;
        // at most ¾ of the grid's width: the tiles stay readable round it
        let max = (w * 0.75).min(w - 8.0 * PX) - lead - 20.0 * PX;
        let words = fit_names(d, head, list, size, max.max(10.0));
        let pw = d.width(&words, size) + lead + 20.0 * PX;
        let px = if down { x + (w - pw) / 2.0 } else { x + w - pw - 4.0 * PX };
        let py = if down { y + h - ph - 3.0 * PY } else { y + 3.0 * PY };
        ringed(d, [px, py, pw, ph], PEEK_PILL / 2.0, 1.5, s.ring, s.well);
        triangle(d, [px + 10.0 * PX, py + (ph - tri * PY / PX) / 2.0, tri, tri * PY / PX], down, s.ring);
        d.text(&words, px + 10.0 * PX + lead, py + (ph - size) / 2.0, size, hex(look::INK));
        d.hit([px, py, pw, ph], pointer::Act::Page(p, if down { 1 } else { -1 }));
    };
    if !above.is_empty() {
        // a heading on top is a clean edge: left as it is
        if !matches!(v.lines.get(v.top), Some(Line::Head(_))) {
            fade(d, true);
        }
        pill(d, "", &names(&above), false);
    }
    if more > 0 || !below.is_empty() {
        fade(d, false);
        let head = match (more, below.is_empty()) {
            (0, _) => String::new(),
            (n, true) => format!("{n} more"),
            (n, false) => format!("{n} more: "),
        };
        pill(d, &head, &names(&below), true);
    }
}

/// B382: a section's heading in `[x, y, w, h]`: its name (a gold star before Favorites), its count, and a divider
/// line on to the column's edge.
pub(super) fn heading(d: &mut Draw, sec: &Section, [x, y, w, h]: [f32; 4], s: &Seat) {
    let size = 15.0 * PY;
    let ty = y + (h - size) / 2.0;
    let mut tx = x + 2.0 * PX;
    if sec.id == tabs::FAVORITES {
        let ss = size * 1.3;
        d.outlined(|d| d.text("*", tx, ty - 1.0 * PY, ss, GOLD));
        tx += d.width("*", ss) + 4.0 * PX;
    }
    let count = sec.cells.len().to_string();
    let cs = 12.0 * PY;
    let cw = d.width(&count, cs) + 10.0 * PX;
    let name = ellipsis(d, &sec.name, size, (x + w - tx - cw - 16.0 * PX).max(10.0));
    d.text(&name, tx, ty, size, hex(look::INK));
    tx += d.width(&name, size) + 6.0 * PX;
    rounded(d, [tx, y + (h - cs - 4.0 * PY) / 2.0, cw, cs + 4.0 * PY], (cs + 4.0) / 2.0, s.well, 128.0);
    d.centred(&count, tx + cw / 2.0, y + (h - cs) / 2.0, cs, s.soft);
    tx += cw + 8.0 * PX;
    if tx < x + w {
        d.q(Tex::Solid, [0.0; 4], [tx, y + h / 2.0 - 1.0 * PY, x + w - tx, 2.0 * PY], hex(look::RULE), 128.0);
    }
}

/// M148: how much of a heading's width [`heading`] fills with `sec`'s name and count, before its rule.
pub(super) fn heading_w(d: &Draw, sec: &Section) -> f32 {
    let (size, cs) = (15.0 * PY, 12.0 * PY);
    let star = if sec.id == tabs::FAVORITES { d.width("*", size * 1.3) + 4.0 * PX } else { 0.0 };
    2.0 * PX + star + d.width(&sec.name, size) + 6.0 * PX + d.width(&sec.cells.len().to_string(), cs) + 10.0 * PX
}

/// B927: the name pill's words: it says Start (Options / + / N) changes the name, so a pad's Start glyph beside it
/// never reads as starting the match (short, to fit beside the seat's name).
const NAME_PILL: &str = "Rename";

/// [`seat_band`] with nothing after its words (the controllers page's).
#[allow(clippy::too_many_arguments)]
pub(in crate::play::main_menu) fn band(d: &mut Draw, s: &Seat, at: [f32; 4], solid: bool, p: usize, own: Option<&str>, name: &str, device: &str, side: &str, glyph: Option<(legend::Style, u8)>, drop: bool, naming: Option<(Option<Entity>, &str)>) {
    seat_band(d, s, at, solid, p, own, name, device, side, glyph, drop, naming, 0.0);
}

/// Where a header band's words after the seat are: their left, right and middle (down).
#[derive(Clone, Copy, Debug)]
pub(super) struct BandLine {
    pub left: f32,
    pub right: f32,
    pub mid: f32,
}

/// F154a: a band lower than this (mockup px) has its words on one line (the select's); a taller one (the
/// controllers page's) the name over the device.
const ONE_LINE: f32 = 44.0;
/// F154a: the one line's words: the seat's (device, player or computer), at least this small before they are cut;
/// what comes after them (a ping).
const LINE_S: f32 = 16.0;
const LINE_MIN: f32 = 12.0;
const AFTER_S: f32 = 12.0;

/// A band's `side` pill as drawn: whole, its short words, or its button alone.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Whole,
    Short,
    Key,
    None,
}

/// A band's name pill as drawn: its button and words, the words alone, or none.
#[derive(Clone, Copy, PartialEq)]
enum Naming {
    Whole,
    Words,
    None,
}

/// F154a: the pills of a one-line band, from whole to least: the first that leaves the seat's words room is drawn.
const LINE_PILLS: [(Side, Naming); 6] = [(Side::Whole, Naming::Whole), (Side::Short, Naming::Whole), (Side::Short, Naming::Words), (Side::Short, Naming::None), (Side::Key, Naming::None), (Side::None, Naming::None)];
/// A two-line band's: the side pill left out where it leaves no room for a name.
const TALL_PILLS: [(Side, Naming); 4] = [(Side::Whole, Naming::Whole), (Side::Whole, Naming::None), (Side::None, Naming::Whole), (Side::None, Naming::None)];

/// B422: seat `p`'s header band in `[x, y, w, h]`: `solid` the seat's colour (a computer player's light, its words
/// dark), its top corners the card's; a big `1P` (B541: the player's `own` name in its place, set as the original's
/// slot-label tags are), then `name` and `device`: on one line in a low band (F154a: the select's, `name` the seat's
/// device, player or computer), else `name` over `device`; and the `side` pill on the right (`glyph`'s button art
/// before it; left of the ✕ when `drop`), the `naming` pill left of it. `tail`: the room kept clear after the words.
#[allow(clippy::too_many_arguments)]
pub(super) fn seat_band(d: &mut Draw, s: &Seat, [x, y, w, h]: [f32; 4], solid: bool, p: usize, own: Option<&str>, name: &str, device: &str, side: &str, glyph: Option<(legend::Style, u8)>, drop: bool, naming: Option<(Option<Entity>, &str)>, tail: f32) -> BandLine {
    // B471: the panel's header strip inside the card's outline, a dark rule under it; a computer player's in the
    // seat's light tint with dark words
    let (fill, ink) = if solid { (s.ring, s.ink) } else { (s.sel, hex(look::INK)) };
    let one = h < ONE_LINE * PY;
    let t = look::RIM;
    d.q(Tex::Solid, [0.0; 4], [x + t * PX, y + t * PY, w - 2.0 * t * PX, h - t * PY], fill, 128.0);
    d.out.last_mut().unwrap().round = [(14.0 - t) * PX, (14.0 - t) * PX, 0.0, 0.0];
    d.q(Tex::Solid, [0.0; 4], [x + t * PX, y + h, w - 2.0 * t * PX, 2.5 * PY], hex(look::INK), 128.0);
    // the middle of the strip inside the outline
    let mid = if one { y + (h + t * PY) / 2.0 } else { y + h / 2.0 };
    let big = if one { 27.0 } else { 36.0 } * PY;
    let tag = format!("{}P", p + 1);
    let tx = x + if one { 10.0 } else { 12.0 } * PX;
    let nx = match own {
        Some(own) => {
            // the words' box as tall as the 1P's caps and its outline
            let th = if one { 24.0 } else { 32.0 } * PY;
            let r = super::super::names::tag_rect(own, [tx, mid - th / 2.0], th);
            d.q(Tex::Name(p), [0.0; 4], r, WHITE, 128.0);
            r[0] + r[2] + 8.0 * PX
        }
        None => {
            d.text(&tag, tx, mid - big / 2.0 + if one { 1.0 } else { 2.0 } * PY, big, ink);
            tx + d.width(&tag, big) + if one { 8.0 } else { 10.0 } * PX
        }
    };
    // concept: a button hint (Swap teams / Leave / Remove / Kick) in an outlined pill like the Name's: [○] Leave;
    // the keyboard's Leave is the Esc chip
    // B1084: on a touch screen the keyboard's seat is the touch screen's: its Leave pill without the Esc chip
    let keys_leave = glyph.is_none() && side == "Leave";
    let chip_name = if keys_leave && !super::super::title_bar::taps_only() { "Esc" } else { "" };
    let hint = glyph.is_some() || keys_leave;
    let (ts, gh, sh) = (12.0 * PY, 16.0 * PY, if one { 24.0 } else { 20.0 } * PY);
    let (pad, gap, kgap) = (if one { 7.0 } else { 8.0 } * PX, if one { 6.0 } else { 8.0 } * PX, 4.0 * PX);
    let gw = match glyph {
        Some((g, i)) => gh * legend::glyph_aspect(g, i),
        None if hint && !chip_name.is_empty() => chip_w(d, chip_name, gh),
        None => 0.0,
    };
    let short = if side == "Swap teams" { "Swap" } else { side };
    // the side pill's words and width as `k`; without a button of its own (touch) its words are all it has
    let side_as = |d: &Draw, k: Side| {
        let words = match k {
            Side::Whole => side,
            Side::Short => short,
            Side::Key if gw > 0.0 => "",
            Side::Key => short,
            Side::None => return None,
        };
        let kg = if gw > 0.0 && !words.is_empty() { gw + kgap } else { gw };
        (!side.is_empty()).then(|| (words, kg, d.width(words, ts) + 2.0 * pad + kg))
    };
    let naming_as = |d: &Draw, k: Naming| {
        let (dev, b) = naming.filter(|_| k != Naming::None)?;
        let kw = if k == Naming::Whole { key_w(d, dev, GamepadButton::Start, b, gh) } else { 0.0 };
        let kg = if kw > 0.0 { kw + kgap } else { 0.0 };
        Some((dev, b, kg, d.width(NAME_PILL, ts) + 2.0 * pad + kg))
    };
    let edge = x + w - if one { 9.0 } else { 12.0 } * PX - if drop { 30.0 } else { 0.0 };
    // where the words' room ends with the pills as `k`
    let end_at = |d: &Draw, (sk, nk): (Side, Naming)| edge - side_as(d, sk).map_or(0.0, |v| v.2 + gap) - naming_as(d, nk).map_or(0.0, |v| v.3 + gap) - tail;
    let after = if device.is_empty() { 0.0 } else { d.width(device, AFTER_S * PY) + 7.0 * PX };
    let least = if one { d.width(name, LINE_MIN * PY) + after } else { 48.0 * PX };
    let pills: &[(Side, Naming)] = if one { &LINE_PILLS } else { &TALL_PILLS };
    let &(sk, nk) = pills.iter().find(|&&k| end_at(d, k) - nx >= least).unwrap_or(&pills[pills.len() - 1]);
    let mut right = edge;
    if let Some((words, kg, sw)) = side_as(d, sk) {
        let (sx, sy, gy) = (right - sw, mid - sh / 2.0, mid - gh / 2.0);
        if hint {
            look::outlined_pill(d, [sx, sy, sw, sh], hex(look::GREY), 2.0);
            match glyph {
                Some((g, i)) => d.q(Tex::Glyph(g, i), [0.0; 4], [sx + pad, gy, gw, gh], WHITE, 128.0),
                None if !chip_name.is_empty() => _ = chip(d, chip_name, [sx + pad, gy], gh, WHITE),
                None => {}
            }
            d.text(words, sx + pad + kg, mid - ts / 2.0, ts, WHITE);
            // F33: the host's / 1P's Remove (Kick) pill takes a tap, as its button
            if matches!(side, "Remove" | "Kick") {
                d.hit([sx, sy, sw, sh], super::super::pointer::Act::Drop(p));
            }
            // F135a: the keyboard's (the touch screen's) seat's Leave takes a tap, as its Esc (a controller's seat
            // leaves by its own ○)
            if side == "Leave" && glyph.is_none() {
                d.hit([sx, sy, sw, sh], super::super::pointer::press(|k| k.back = true));
            }
        } else {
            rounded(d, [sx, sy, sw, sh], 10.0, hex(BG), 128.0);
            d.centred(words, sx + sw / 2.0, mid - ts / 2.0, ts, WHITE);
        }
        right = sx - gap;
    }
    // concept: the seat's name button (Start / Options / + / N) in a pill like the costume's: [N] Rename
    if let Some((dev, b, kg, pw)) = naming_as(d, nk) {
        let r @ [px, py, ..] = [right - pw, mid - sh / 2.0, pw, sh];
        look::outlined_pill(d, r, hex(look::GREY), 2.0);
        if kg > 0.0 {
            key(d, dev, GamepadButton::Start, b, [px + pad, py + (sh - gh) / 2.0], gh);
        }
        d.text(NAME_PILL, px + pad + kg, mid - ts / 2.0, ts, WHITE);
        // F135a: the keyboard's (the touch screen's) seat's Rename takes a tap, as its N
        if dev.is_none() {
            d.hit(r, super::super::pointer::press(|k| k.name = true));
        }
    }
    let room = (end_at(d, (sk, nk)) - nx).max(10.0);
    if one {
        // the seat's words shrink to `LINE_MIN` for the room, then are cut; what comes after them keeps its size
        let ns = LINE_S * PY * ((room - after) / d.width(name, LINE_S * PY).max(1.0)).clamp(LINE_MIN / LINE_S, 1.0);
        let name = ellipsis(d, name, ns, (room - after).max(10.0));
        d.text(&name, nx, mid - ns / 2.0, ns, ink);
        let mut end = nx + d.width(&name, ns);
        if !device.is_empty() {
            let ds = AFTER_S * PY;
            let device = ellipsis(d, device, ds, (nx + room - end - 7.0 * PX).max(10.0));
            d.text(&device, end + 7.0 * PX, mid - ds / 2.0 + (ns - ds) * 0.2, ds, ink);
            end += 7.0 * PX + d.width(&device, ds);
        }
        return BandLine { left: nx, right: end, mid };
    }
    let (ns, ds) = (20.0 * PY, 12.0 * PY);
    let top = y + (h - ns - 3.0 * PY - ds) / 2.0;
    let name = ellipsis(d, name, ns, room);
    d.text(&name, nx, top, ns, ink);
    let device = ellipsis(d, device, ds, room);
    d.text(&device, nx, top + ns + 3.0 * PY, ds, ink);
    BandLine { left: nx, right: nx + d.width(&device, ds), mid: top + ns + 3.0 * PY + ds / 2.0 }
}

/// B425: the Get more chip's words, longest first: the first that fits after the section chips is shown.
pub(super) const GET_MORE: [&str; 3] = ["+ Get more characters", "+ Get more", "+ More"];

/// B425: a [`GET_MORE`] chip's width for `s`.
pub(super) fn more_w(d: &Draw, s: &str) -> f32 {
    2.0 * 9.0 * PX + d.width(s, 13.0 * PY)
}

/// B425: which of the Get more chip's `labels` (widths, longest first) ends a heading (M148; the rail before): the
/// longest that fits after its words (`total` wide) and a `gap` in `room`; else the longest that leaves them half the
/// room; else the shortest. Never squeezed.
pub(in crate::play::main_menu) fn more_label(total: f32, room: f32, gap: f32, labels: &[f32]) -> usize {
    let last = labels.len().saturating_sub(1);
    labels.iter().position(|&w| total + gap + w <= room).or_else(|| labels.iter().position(|&w| w + gap <= room / 2.0)).unwrap_or(last)
}

/// B425: the Get more ghost chip in `[x, y, w, h]`: a dashed outline in the seat's soft colour, its words the same.
pub(super) fn get_more(d: &mut Draw, label: &str, [x, y, w, h]: [f32; 4], s: &Seat) {
    let size = 13.0 * PY;
    dashed(d, [x, y, w, h], h / PY / 2.0, 1.5, s.soft, s.bg);
    d.text(label, x + 9.0 * PX, y + (h - size) / 2.0, size, s.soft);
}

/// B422: a `1P`–`4P` tag in each of `seats`' colours along tile `[x, y, w, h]`'s foot, left to right. B666: a row
/// wider than the tile (three or four players on one tile) shrinks to fit, so 4P's tag isn't the one left off.
pub(super) fn tags(d: &mut Draw, [x, y, w, h]: [f32; 4], seats: &[usize]) {
    let full = (16.0 * PY).min(h * 0.3);
    let names: Vec<String> = seats.iter().map(|q| format!("{}P", q + 1)).collect();
    let widths: Vec<f32> = names.iter().map(|t| d.width(t, full * 0.72) + 6.0 * PX).collect();
    let k = tag_scale(&widths, 2.0 * PX, w - 2.0 * PX);
    let (th, gap) = (full * k, 2.0 * PX * k);
    let size = th * 0.72;
    let mut tx = x + 2.0 * PX;
    for (&q, (t, tw)) in seats.iter().zip(names.iter().zip(widths)) {
        let tw = tw * k;
        let s = seat(q);
        ringed(d, [tx, y + h - th - 2.0 * PY, tw, th], 5.0, 1.5, hex(BG), s.ring);
        d.centred(t, tx + tw / 2.0, y + h - th - 2.0 * PY + (th - size) / 2.0, size, s.ink);
        tx += tw + gap;
    }
}

/// B666: the factor a row of tags `widths` wide with `gap` between them shrinks by to fit `room` (1 if it does).
pub(super) fn tag_scale(widths: &[f32], gap: f32, room: f32) -> f32 {
    let total = widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32;
    if total <= room { 1.0 } else { room.max(0.0) / total }
}

#[cfg(test)]
#[path = "touch_caps_tests.rs"]
mod touch_caps_tests;

#[cfg(test)]
#[path = "header_tests.rs"]
mod header_tests;
