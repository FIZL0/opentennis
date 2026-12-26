//! B368: the character select (`Screen::Chars`: the local roster and, until B370's lobby, an online
//! room's) as one column per player (`plan/B368.md`, the approved 1280×720 mockup). Each column is its player's own:
//! the header (seat, character, device), M128's compact top (a small 3D thumbnail beside the character's name, hand and
//! costume, the costume and hand pills, the play style and the five grades as a row of letter tiles), and a grid of
//! face tiles that scrolls inside that column only (B382: one grid, a heading per section, `tabs.rs`). Sizes are the
//! mockup's pixels at 720 lines ([`PY`] units down, [`PX`] across, so a tile is square on screen); a column fits
//! at least [`MIN_COLS`] tiles a row, more where [`TILE`]-wide ones fit (18 / 8 / 5 / 5 for 1–4 columns at 16:9), a
//! taller view more rows.

use bevy::prelude::*;

use super::super::controls::Bindings;
use super::tabs::{self, Line, Section};
use super::{C02, CHAR_NAMES, Dev, Draw, GOLD, Menu, RANDOM_TILE, STYLE_NAMES, Tex, Text, WHITE, Who, home, legend, look, pointer, tile_face};

mod draw;
mod stats;
mod band;
mod pills;
mod card;
// F154a: the play style and skill tier along the portrait's foot
mod tier;
/// T165: the select on its own, without the disc, for the Roster lab page
pub(super) mod lab;
// F135a: the touch screen's Favorite button on the card
mod fav_button;
// F136: on a touch screen, the card's slim strip while its grid is scrolled
mod touch_band;
// F154c: a touch card's costume stepper, hand and Favorite in one row
mod touch_controls;
// B1160: the touch screen's seat says Touch
mod seat_name;
// B854: a doubles cup's team names over their pairs
pub(super) mod teams;
// B855: a doubles cup's teams keep their two people
pub(super) mod pairs;
// B1147: one Menu Size for the select and the pages that open it
pub(super) mod fit;
// B1116: the shared title band and tab on the local select's top bar
pub(super) mod local_top;
pub(super) use draw::*;
pub(super) use stats::*;
pub(super) use band::*;
use pills::*;
pub(super) use card::*;

/// One mockup pixel in the menu's units: down, and across (a unit across is 14/15 of one down on screen: 640 across
/// a 4:3 screen 448 high).
pub(super) const PY: f32 = 448.0 / 720.0;
pub(super) const PX: f32 = PY * 15.0 / 14.0;

/// The mockup's sizes (px at 720 lines): the top bar over the columns, the side margins and the columns' gap, a
/// column's padding and the gap between its rows, the rows' heights (B422: the seat's header band across the card's
/// top; M128: the thumbnail's shape, 124×172 at 1080 lines, the pills beside it and the
/// foot's Ready pill), a tile and its gap, the scroll bar, a section's heading (B382).
const TOP_BAR: f32 = 60.0;
pub(super) const MARGIN: f32 = 24.0;
const GAP: f32 = 12.0;
const PAD: f32 = 8.0;
const ROW_GAP: f32 = 6.0;
const BAND: f32 = 36.0;
const PILL: f32 = 22.0;
const THUMB_W: f32 = 124.0 * 720.0 / 1080.0;
const THUMB_H: f32 = 172.0 * 720.0 / 1080.0;
/// F154b: the top row's height, kept low so the faces get the room: the thumbnail with the name, the pills and the
/// stats stacked beside it, and a wide card's (three zones across: the thumbnail, the name over the pills, the stats).
const TOP_H: f32 = 108.0;
const TOP_H_WIDE: f32 = 88.0;
/// F154b: from this width (mockup px) a card is a wide one.
const WIDE_CARD: f32 = 440.0;
/// F154b: a wide card's thumbnail and stats zones at their widest, and the gap between its zones (mockup px).
const WIDE_THUMB: f32 = 220.0;
const WIDE_STATS: f32 = 420.0;
const ZONE_GAP: f32 = 12.0;
const FOOT: f32 = 20.0;
const TILE: f32 = 60.0;
/// M128: the fewest tiles a row (25 faces on view in a quarter-width column at 16:9, 5 × 5).
pub(super) const MIN_COLS: usize = 5;
const TILE_GAP: f32 = 6.0;
const BAR: f32 = 6.0;
const HEADING: f32 = 22.0;
/// B426: the least of a row that shows under the grid's last whole line.
const PEEK: f32 = 12.0;
/// M128: down the words beside the thumbnail (px from its top): the character's name (F154a: alone, its play style on
/// the thumbnail), the pills and the grade meters, and the sizes of the ones without a constant of their own.
const NAME_Y: f32 = 0.0;
const NAME_S: f32 = 17.0;
const STYLE_S: f32 = 13.0;
const PILLS_Y: f32 = 19.0;
const GRADES_Y: f32 = 43.0;
/// F154b: a wide card's name and its two pills, one over the other (px from the thumbnail's top).
const WIDE_NAME_Y: f32 = 3.0;
const WIDE_PILLS_Y: f32 = 27.0;
const WIDE_PILLS_GAP: f32 = 6.0;

pub(super) use super::frame::hex;

/// The screen's background.
pub(super) const BG: u32 = 0x0e1a2e;

/// A seat's colours (B422's "Players" board): its own colour (the header band, the cursor's tile) and the words on it,
/// the same character's other tile, the column's body, a light well (counts, the scroll bar's track), a tile, soft
/// words. The four differ in lightness too, not just hue (yellow, green, red, blue from light to dark), so they tell
/// apart side by side for anyone. B471: on the main menu's off-white panel (`look`), the seat's colour its accent.
pub(super) struct Seat {
    pub ring: [f32; 3],
    pub ink: [f32; 3],
    pub sel: [f32; 3],
    pub bg: [f32; 3],
    pub well: [f32; 3],
    pub tile: [f32; 3],
    pub soft: [f32; 3],
}

pub(super) fn seat(p: usize) -> Seat {
    const C: [[u32; 7]; 4] = [
        [0xe0404c, 0xffffff, 0xf4b9be, 0xfbf9fd, 0xe2d9ea, 0xefe8f5, 0x6b6478],
        [0xffd84a, 0x2a2008, 0xf7dd8a, 0xfbf9fd, 0xe2d9ea, 0xefe8f5, 0x6b6478],
        [0x3a6fd8, 0xffffff, 0xb9cbf3, 0xfbf9fd, 0xe2d9ea, 0xefe8f5, 0x6b6478],
        [0x3aa45a, 0xffffff, 0xb6e2c2, 0xfbf9fd, 0xe2d9ea, 0xefe8f5, 0x6b6478],
    ];
    let [ring, ink, sel, bg, well, tile, soft] = C[p % 4].map(hex);
    Seat { ring, ink, sel, bg, well, tile, soft }
}

/// The select's player columns on a view (`Grid::view`): how many tiles a row and rows on view each column's grid
/// has, and where each part of a column goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Columns {
    /// Player columns.
    pub n: usize,
    /// Tiles a row, and the rows on view (under one heading: B382).
    pub cols: usize,
    pub rows: usize,
    /// A tile's width and height (square on screen), and the gaps between them across and down.
    pub tile: [f32; 2],
    gap: [f32; 2],
    /// A full column's box (the first's place), and each column's left and width (M120: online, another machine's
    /// seats and open ones are compact cards, narrower than this machine's players' columns).
    first: [f32; 4],
    xs: [[f32; 2]; 4],
    /// Each column's top and height: the first's, or two rows of two in a tall window ([`STACK`]).
    ys: [[f32; 2]; 4],
    /// M128: the grid's height: everything under the top row, a part row peeking under the last whole line.
    grid: f32,
    /// B616: the footer's height (two lines with a handicap stepper that won't fit on one).
    foot: f32,
    /// B616: whether a card keeps its least height: its top, footer and a whole row of tiles under a heading.
    pub whole: bool,
    /// F136: the top band folded into the slim strip (`touch_band`), the grid grown into its room.
    slim: bool,
    /// F154b: whether the full cards are wide ones ([`WIDE_CARD`]): their top in three zones across.
    wide: bool,
    /// F154c: on a touch screen: a wide card's middle zone has room for the touch controls (`touch_controls`).
    touch: bool,
}

/// The parts of a player's column.
pub(super) struct Parts {
    pub card: [f32; 4],
    /// B422: the seat's header band, across the card's top.
    pub head: [f32; 4],
    /// M128: the compact top: the thumbnail on the left, the name and pills beside it (`info`), the pills' place in
    /// that; F154b: the grades' (`stats`), under the pills or, on a wide card, the right end's zone.
    pub top: [f32; 4],
    pub preview: [f32; 4],
    pub info: [f32; 4],
    pub pills: [f32; 4],
    pub stats: [f32; 4],
    /// The tiles on view, and the scroll bar right of them.
    pub grid: [f32; 4],
    pub bar: [f32; 4],
    pub foot: [f32; 4],
}

/// The select's `n` player columns on `view` (left, top, right, bottom).
#[cfg(test)]
pub(super) fn columns(view: [f32; 4], n: usize) -> Columns {
    columns_mixed(view, n, [false; 4])
}

/// Three or four full columns in a portrait view (this many times taller than wide) go two to a row instead (1P 2P
/// over 3P 4P), filling it.
const STACK: f32 = 1.3;

/// M120: a compact card's width (mockup px), at most an even share of the row.
const COMPACT_W: f32 = 300.0;

/// The select's `n` player columns on `view`, the `compact` ones (online: another machine's players, the open seats)
/// as narrow cards, the rest sharing what's left.
pub(super) fn columns_mixed(view: [f32; 4], n: usize, compact: [bool; 4]) -> Columns {
    columns_stepped(view, n, compact, false)
}

/// B616: [`columns_mixed`] with `stepper`, the local confirm screen's handicap stepper in each full card's footer: a
/// footer a second line high where the card is too narrow for it on one (`handicap::Foot`).
pub(super) fn columns_stepped(view: [f32; 4], n: usize, compact: [bool; 4], stepper: bool) -> Columns {
    let n = n.max(1);
    let [l, t, r, b] = view;
    let top = t + TOP_BAR * PY;
    let k = (0..n.min(4)).filter(|&p| compact[p]).count();
    let stack = n >= 3 && k == 0 && (b - t) / PY > STACK * (r - l) / PX;
    let across = if stack { 2 } else { n };
    let room = r - l - 2.0 * MARGIN * PX - GAP * PX * (across - 1) as f32;
    let even = room / across as f32;
    let cw = if k < n { (COMPACT_W * PX).min(even) } else { even };
    let w = if k < n { (room - k as f32 * cw) / (across - k) as f32 } else { even };
    let h = if stack { (b - top - GAP * PY) / 2.0 } else { b - top };
    let (mut xs, mut ys) = ([[0.0; 2]; 4], [[top, h]; 4]);
    let mut x = l + MARGIN * PX;
    for p in 0..n.min(4) {
        if p == across {
            x = l + MARGIN * PX;
        }
        let pw = if compact[p] { cw } else { w };
        xs[p] = [x, pw];
        ys[p][0] = top + (p / across) as f32 * (h + GAP * PY);
        x += pw + GAP * PX;
    }
    let inner = w - 2.0 * PAD * PX;
    // the tiles fill the width left of the scroll bar's lane: as many `TILE` wide as fit, M128: at least `MIN_COLS`
    let gx = TILE_GAP * PX;
    let gw = inner - (BAR + TILE_GAP) * PX;
    let cols = (((gw + gx) / (TILE * PX + gx)) as usize).max(MIN_COLS);
    let tw = ((gw - gx * (cols - 1) as f32) / cols as f32).max(1.0);
    let th = tw * PY / PX;
    let gy = TILE_GAP * PY;
    let foot = match stepper {
        true => super::handicap::Foot::of(inner).lines() as f32 * (FOOT + ROW_GAP) - ROW_GAP,
        false => FOOT,
    };
    let wide = w >= WIDE_CARD * PX;
    let fixed = (BAND + 2.0 * PAD + band_h(wide) + foot + 2.0 * ROW_GAP) * PY;
    // M128: the grid takes the rest; B382: room for a heading over its rows
    let room = h - fixed - (HEADING * PY + gy);
    let rows = (((room + gy) / (th + gy)) as usize).max(1);
    let grid = room.max(rows as f32 * (th + gy) - gy) + HEADING * PY + gy;
    let whole = room >= th - 1e-3;
    Columns { n, cols, rows, tile: [tw, th], gap: [gx, gy], first: [l + MARGIN * PX, top, w, h], xs, ys, grid, foot: foot * PY, whole, slim: false, wide, touch: false }
}

/// F154b: a full card's top row's height (mockup px).
fn band_h(wide: bool) -> f32 {
    if wide { TOP_H_WIDE } else { TOP_H }
}

impl Columns {
    /// F154c: the columns on a touch screen.
    pub(super) fn touched(self) -> Self {
        Self { touch: true, ..self }
    }

    /// Player `p`'s column.
    pub fn parts(&self, p: usize) -> Parts {
        let [top, h] = self.ys[p.min(3)];
        let [x, w] = self.xs[p.min(3)];
        let (ix, iw) = (x + PAD * PX, w - 2.0 * PAD * PX);
        let head = [x, top, w, BAND * PY];
        let mut y = top + (BAND + PAD) * PY;
        let mut next = |hh: f32| {
            let r = [ix, y, iw, hh];
            y += hh + ROW_GAP * PY;
            r
        };
        let top_ = next(self.top_h());
        let [_, ty, _, th] = top_;
        let (preview, info, pills, stats);
        if self.wide {
            // F154b: three zones across: the thumbnail, the name over the two pills, the stats at the right end
            let (tw, gap) = ((WIDE_THUMB * PX).min(iw * 0.38), ZONE_GAP * PX);
            let rest = iw - tw - 2.0 * gap;
            let sw = (rest / 2.0).min(WIDE_STATS * PX);
            // F154c: the touch controls' room, from the zones beside them
            let more = if self.touch { (touch_controls::info_w(gap) - (rest - sw)).clamp(0.0, iw * 0.2) } else { 0.0 };
            let (tw, sw, rest) = (tw - more * 0.6, sw - more * 0.4, rest + more * 0.6);
            preview = [ix, ty, tw, th];
            info = [ix + tw + gap, ty, rest - sw, th];
            pills = [info[0], ty + WIDE_PILLS_Y * PY, info[2], (2.0 * PILL + WIDE_PILLS_GAP) * PY];
            let sh = (5.0 * METER_ROW * PY).min(th);
            stats = [ix + iw - sw, ty + (th - sh) / 2.0, sw, sh];
        } else {
            // M128: the thumbnail its 124×172 (M148: grown to the row's height; narrower in a column too narrow for
            // the words beside it), the rest beside it
            let (tw, gap) = ((THUMB_W * TOP_H / THUMB_H * PX).min(iw * 0.4), ROW_GAP * PX);
            preview = [ix, ty, tw, th];
            info = [ix + tw + gap, ty, iw - tw - gap, th];
            pills = [info[0], ty + PILLS_Y * PY, info[2], PILL * PY];
            stats = [info[0], ty + GRADES_Y * PY, info[2], th - GRADES_Y * PY];
        }
        let gh = self.grid_h();
        let grid = next(gh);
        let foot = [ix, top + h - PAD * PY - self.foot, iw, self.foot];
        let bar = [ix + iw - BAR * PX, grid[1], BAR * PX, gh];
        Parts { card: [x, top, w, h], head, top: top_, preview, info, pills, stats, grid: [ix, grid[1], iw - (BAR + TILE_GAP) * PX, gh], bar, foot }
    }

    /// B975a: how much taller the view would have to be for every card to keep its least height ([`Self::whole`]):
    /// 0 when they do; twice a card's shortfall with the cards in two rows of two.
    pub fn short(&self) -> f32 {
        let h = self.ys[0][1];
        let fixed = (BAND + 2.0 * PAD + band_h(self.wide) + 2.0 * ROW_GAP) * PY + self.foot;
        let room = h - fixed - (HEADING * PY + self.gap[1]);
        let stacked = self.n >= 3 && self.ys[2][0] > self.ys[0][0];
        (self.tile[1] - room).max(0.0) * if stacked { 2.0 } else { 1.0 }
    }

    /// The grid's height: at least `rows` rows of tiles and a heading.
    fn grid_h(&self) -> f32 {
        self.grid
    }

    /// B382: a line's height (without the gap under it).
    fn line_h(&self, l: Line) -> f32 {
        match l {
            Line::Head(_) => HEADING * PY,
            Line::Tiles(..) => self.tile[1],
        }
    }

    /// B382: how many of `lines` from `top` the grid shows whole (at least one).
    pub fn fit(&self, lines: &[Line], top: usize) -> usize {
        let room = self.grid_h() + self.gap[1] + 0.01;
        let mut used = 0.0;
        let n = lines.iter().skip(top).take_while(|&&l| {
            used += self.line_h(l) + self.gap[1];
            used <= room
        });
        n.count().max(1)
    }

    /// B382: the furthest the grid scrolls: the first line that shows the last.
    pub fn last_top(&self, lines: &[Line]) -> usize {
        (0..lines.len()).find(|&t| t + self.fit(lines, t) >= lines.len()).unwrap_or(0)
    }

    /// B382: player `p`'s column's lines on view in `v`: each heading's section and box, each tile's place
    /// (`tabs::flat`), cell and box.
    pub fn laid(&self, p: usize, v: &View) -> (Vec<(usize, [f32; 4])>, Vec<(usize, Option<Who>, [f32; 4])>) {
        let [x, mut y, w, h] = self.parts(p).grid;
        let [tw, th] = self.tile;
        let (mut heads, mut tiles) = (Vec::new(), Vec::new());
        for &l in &v.lines[v.top..v.end] {
            match l {
                Line::Head(s) => heads.push((s, [x, y, w, HEADING * PY])),
                Line::Tiles(s, i) => {
                    for (j, &c) in v.secs[s].cells[i..].iter().take(self.cols).enumerate() {
                        tiles.push((tabs::flat(&v.secs, s, i + j), c, [x + (tw + self.gap[0]) * j as f32, y, tw, th]));
                    }
                }
            }
            y += self.line_h(l) + self.gap[1];
        }
        // B426: the next row's top in what's left under the last whole line (so a heading at the foot isn't all
        // there is of its section), its boxes cut at the grid's foot
        let left = h + self.parts(p).grid[1] - y;
        if let Some(&Line::Tiles(s, i)) = v.lines.get(v.end)
            && left >= PEEK * PY
        {
            for (j, &c) in v.secs[s].cells[i..].iter().take(self.cols).enumerate() {
                tiles.push((tabs::flat(&v.secs, s, i + j), c, [x + (tw + self.gap[0]) * j as f32, y, tw, th.min(left)]));
            }
        }
        (heads, tiles)
    }
}

/// B382: a column's grid: the sections, their lines, and the lines on view (`top..end`).
#[derive(Debug)]
pub(super) struct View {
    pub secs: Vec<Section>,
    pub lines: Vec<Line>,
    pub top: usize,
    pub end: usize,
}

impl Menu {
    /// B382: player `p`'s column's grid as scrolled (`scroll`'s line, kept on the grid).
    pub(super) fn view(&self, p: usize) -> View {
        let c = self.card_columns(p);
        let secs = self.sections();
        let lines = tabs::lines(&secs, c.cols);
        let top = self.scroll[p].min(c.last_top(&lines));
        let end = (top + c.fit(&lines, top)).min(lines.len());
        View { secs, lines, top, end }
    }

    /// B368: the tiles on view in every column and the players' picks (the face icons to read).
    pub(super) fn on_view(&self) -> Vec<Who> {
        let mut v: Vec<Who> = (0..self.players()).flat_map(|p| self.card_columns(p).laid(p, &self.view(p)).1).filter_map(|t| t.1).collect();
        v.extend((0..self.players()).map(|p| self.who(p)));
        v
    }

    /// The box of the tile at place `k` in player `p`'s column, if it's on view.
    #[cfg(test)]
    pub(super) fn tile_rect(&self, p: usize, k: usize) -> Option<[f32; 4]> {
        self.card_columns(p).laid(p, &self.view(p)).1.into_iter().find(|t| t.0 == k).map(|t| t.2)
    }
}

/// The legend's □ / Tab art (`Tex::Glyph`'s), the mode pill's button.
pub(super) const MODE_GLYPH: u8 = 4;

/// The character select, one column per player.
pub(super) fn chars(d: &mut Draw, m: &Menu, text: &Text, bind: &Bindings, pads: &[Entity]) {
    let [_, t, r, _] = m.grid.view;
    // the background over the whole window
    super::look::backdrop(d);
    // the top bar: the title band and tab, the players and the mode
    let contest = m.contest_title();
    let title = if let Some(t) = &contest { t.as_str() } else if (0..m.players()).all(|p| m.players[p].ready) { "Ready to play?" } else { "Choose your player" };
    // B911: online, the shared title band and tab (`online::top`), as every menu page has, for the Clubhouse's zoom
    if m.online() {
        super::online::top(d, m);
        return online_chars(d, m, text, bind, pads);
    }
    // B1116: the shared title band and tab, as the page before (Match's Singles / Doubles, a contest's page) wears,
    // so the bar keeps its height and the tab its size through the slide; the pills under the band right of the tab
    let x = local_top::band(d, m);
    let x = local_top::settings(d, m, x);
    if contest.is_some() {
        local_top::words(d, m, title, x, local_top::right(m));
        // F22: no mode pill (the match sets it), the match's conditions in the strip
        let c = player_columns(d, m, text, bind, pads);
        let g = m.confirm_geo();
        super::contest::strip(d, &g, &m.contest_cells(text));
        let n = m.players();
        let ready = (0..n).filter(|&p| m.players[p].ready).count();
        let note = if ready == n { "Everyone ready".to_string() } else { format!("{ready} of {n} ready") };
        super::frame::start(d, &g, "Play match", &note, ready == n, false);
        names(d, m, &c);
        return;
    }
    let (mode, fill) = if m.doubles { ("Doubles", 0x2f7d4f) } else { ("Singles", 0x2f5f9d) };
    // B1079: drawn bigger on a touch screen (as tall as Back), round the same middle line
    let ps = super::settings_pill::select_h(m) / super::settings_pill::SELECT_H;
    let ms = 16.0 * PY * ps;
    // F25: the pill says the format; F81: on a Match roster it is the Mode button (1P's L3 / M, or a tap)
    let swaps = m.lead().is_some_and(|d| m.mode_local_opens(d));
    // B427: the button that opens it in 1P's device's art, as the costume and hand pills show theirs
    let glyph = match m.lead() {
        // B1147: none for the on-screen pad's seat either (`art_pad`)
        Some(Dev::Pad(e)) if swaps => m.art_pad(e).map(|e| legend::dev_style(Some(e))),
        // B1084: none for the touch screen's seat (the keyboard's, on a touch screen): the pill is its tap
        Some(Dev::Keys) if swaps && !super::title_bar::taps_only() => Some(legend::dev_style(None)),
        _ => None,
    };
    let gh = 20.0 * PY * ps;
    let gw = glyph.map_or(0.0, |s| gh * legend::glyph_aspect(s, legend::MODE_GLYPH) + 6.0 * PX * ps);
    let mw = d.width(mode, ms) + 28.0 * PX * ps + gw;
    let mx = r - MARGIN * PX - mw;
    let mid = local_top::row_mid(m, t);
    let my = mid - 15.0 * PY * ps;
    local_top::words(d, m, title, x, mx - 12.0 * PX);
    rounded(d, [mx, my, mw, 30.0 * PY * ps], 15.0 * ps, WHITE, 128.0);
    rounded(d, [mx + 2.0 * PX, my + 2.0 * PY, mw - 4.0 * PX, 30.0 * PY * ps - 4.0 * PY], 15.0 * ps - 2.0, hex(fill), 128.0);
    if let Some(style) = glyph {
        d.q(Tex::Glyph(style, legend::MODE_GLYPH), [0.0; 4], [mx + 8.0 * PX * ps, mid - gh / 2.0, gw - 6.0 * PX * ps, gh], WHITE, 128.0);
    }
    d.centred(mode, mx + gw + (mw - gw) / 2.0, my + 7.0 * PY * ps, ms, WHITE);
    if swaps {
        // F81: a tap opens the Mode menu, as 1P's L3 (step checks the device is 1P's; online: `lobby::over`)
        d.hit([mx, my, mw, 30.0 * PY * ps], pointer::Act::Press(super::mode_local::TAP));
    }
    let c = player_columns(d, m, text, bind, pads);
    teams::draw(d, m, &c);
    // F31b: 1P's cursor up on a player card
    super::card_carry::hover_ring(d, m);
    super::confirm::local_foot(d, m, text, bind);
    super::card_remove::raise_taps(d);
    names(d, m, &c);
    // F81: the Mode menu over it all
    super::mode_local::draw(d, m);
}

/// B1009: how far the local select's top bar (and the cards under it) drops on a touch screen, so the touch pad's
/// shoulder row (L1, R1, Select, Start) isn't over the Back and Mode pills: as the online lobby's (`pad_drop`); 0
/// online (the lobby drops its own) and without the pad.
pub(super) fn pad_drop_local(m: &Menu) -> f32 {
    if m.online() { 0.0 } else { m.pad_drop() }
}

/// M121: the online select, which is the lobby: the relay's notice band (over the top bar), the columns, the lobby around them (its top
/// bar's buttons, the strip, Leave and Start: `lobby::over`), the name pickers over it all.
fn online_chars(d: &mut Draw, m: &Menu, text: &Text, bind: &Bindings, pads: &[Entity]) {
    // B975a: the cards cut to the lobby's rows area where it scrolls
    let from = super::online::lobby_scroll::mark(d);
    let c = player_columns(d, m, text, bind, pads);
    super::online::lobby_scroll::clip(d, m, from);
    super::online::lobby_over(d, m);
    super::card_remove::raise_taps(d);
    names(d, m, &c);
}

/// The player columns.
fn player_columns(d: &mut Draw, m: &Menu, text: &Text, bind: &Bindings, pads: &[Entity]) -> Columns {
    let c = m.columns();
    let pointer_p = m.driven(pointer::device(m, pads));
    // F124: a tap or drag on any player card, under what the columns draw
    super::card_carry::card_hits(d, m);
    let mut sliding = Vec::new();
    let mut held = Vec::new();
    for p in 0..c.n {
        let start = d.out.len();
        column(d, m, text, bind, pads, &c, p, pointer_p == Some(p));
        hidden_by_name_picker(d, m, &c, p, start);
        // F31: the card 1P carries lifts off, drawn last
        if super::card_carry::lifted(m, p) {
            held = super::card_carry::lift(d, m, p, start);
            continue;
        }
        // a player who just changed sides slides over from their old column, over the others
        let [dx, dy] = m.cols[p];
        if dx != 0.0 || dy != 0.0 {
            sliding.extend(d.out.drain(start..).map(|mut q| {
                q.dst[0] += dx;
                q.dst[1] += dy;
                q
            }));
        }
    }
    d.out.extend(sliding);
    super::card_carry::over(d, m, held);
    c
}

/// B577: player `p`'s name picker is open: the quads of its card from `start` on that the picker covers are dropped
/// (its box is all but opaque), so four open pickers over a full select stay within the menu's quad pool instead of
/// losing their keys off its end.
fn hidden_by_name_picker(d: &mut Draw, m: &Menu, c: &Columns, p: usize, start: usize) {
    if !m.naming(p) {
        return;
    }
    let [x, y, w, h] = c.parts(p).card;
    let inside = |r: [f32; 4]| r[0] >= x && r[1] >= y && r[0] + r[2] <= x + w && r[1] + r[3] <= y + h;
    let kept: Vec<_> = d.out.drain(start..).filter(|q| !inside(q.dst)).collect();
    d.out.extend(kept);
}

/// B371: the name pickers over their players' columns (at least 180 wide).
fn names(d: &mut Draw, m: &Menu, c: &Columns) {
    let [l, _, r, _] = m.grid.view;
    for p in 0..c.n {
        let [x, y, w, h] = c.parts(p).card;
        let nw = w.max(180.0).min(r - l);
        super::names::draw(d, m, p, [(x + (w - nw) / 2.0).clamp(l, r - nw), y, nw, h]);
    }
}

/// Whether player `p` of `n` is picking or has picked: who's picking (the old select's rules) is a seated human, else
/// a computer player once the computers before it are done and a human is ready to pick for it (B572: while other
/// humans still pick); online, a seat with a player on it or the one being edited.
fn is_active(m: &Menu, n: usize, p: usize) -> bool {
    let picking = |q: usize| m.seats[q].is_some() || m.bot(q) && (0..n).filter(|&o| m.bot(o)).all(|o| o >= q || m.players[o].ready) && (0..n).any(|o| m.seats[o].is_some() && m.players[o].ready);
    let picking = |q: usize| if m.select_online() { m.seats[q].is_some() || m.remote(q).is_some() || m.net.edit == Some(q) } else { picking(q) };
    // F22: a Challenge partner's card is up from the start
    picking(p) || m.players[p].ready || m.contest.is_some()
}

/// B934: seat `p`'s card face: the select with the COM cursor of the human picking for it (while that is off the card's
/// own tile) in the card's place, else as it is. What the face shows (thumbnail, name, stats, pills) follows the
/// cursor; the card's pick changes only on ✕ (B799).
pub(super) fn card_face(m: &Menu, p: usize) -> std::borrow::Cow<'_, Menu> {
    m.cursor_view(p).map_or(std::borrow::Cow::Borrowed(m), std::borrow::Cow::Owned)
}

/// Player `p`'s column; `mine`: the pointer's device picks for it (its pills take taps).
#[allow(clippy::too_many_arguments)]
fn column(d: &mut Draw, m: &Menu, text: &Text, bind: &Bindings, pads: &[Entity], c: &Columns, p: usize, mine: bool) {
    let n = c.n;
    // F136: a touch screen's card scrolled down: the slim strip over a taller grid
    let slim = if m.slim_card(p, c) { Some(c.slimmed()) } else { None };
    let c = slim.as_ref().unwrap_or(c);
    // B1150: a footer a thumb's height for the Confirm button
    let roomy = m.confirm_room(p, c, mine);
    let c = roomy.as_ref().unwrap_or(c);
    let online = m.select_online();
    let s = seat(p);
    let pl = m.players[p];
    let at = c.parts(p);
    // M120: another machine's seat (or an open one) online: a compact card, no roster
    if m.compact(p) {
        return match m.card_facts(text, p) {
            Some(f) => compact_card(d, m, text, &s, at.card, p, f, false),
            None => open_seat_saying(d, m, &s, at.card, p, m.lobby_join_seat() == Some(p), open_line(m)),
        };
    }
    // a pick locked in (and no pad waiting to take a computer's seat): the same compact card, the roster put away
    if pl.ready && m.seats[p] != Some(Dev::Open) && join_glyph(m, p).is_none() {
        let com = m.seats[p].is_none();
        // F22: a Challenge / Gauntlet computer card says who it is to you
        let owner = match m.contest_owner(p) {
            Some((who, _)) if com => who.to_string(),
            _ if com => "Computer".to_string(),
            _ => seat_name::seat_name(m, p, pads),
        };
        // F71f: a Human-like CPU's level in place of the stock CPU's rank
        let rank = com.then(|| m.brain(p).map_or_else(|| com_line(m, text, p).trim_start_matches("COM - ").to_string(), |l| super::brain::card_words(p, l, super::brain::style_for(text, m.who(p)))));
        let device = (online && !com).then(|| *crate::device::CURRENT.lock().unwrap_or_else(|e| e.into_inner()));
        let f = super::online::Facts { owner, ping: None, path: None, state: "Ready", rank, device, fetching: None };
        return compact_card(d, m, text, &s, at.card, p, f, mine);
    }
    // B828a: an open slot on the local select: "✕ Add CPU"; a computer player 1P added is up from the start
    if m.add_com_slot(p) {
        return add_com_card(d, m, &s, at.card, p);
    }
    let active = is_active(m, n, p) || m.com_added(p);
    // B934: the face (thumbnail, names, stats) says what the COM cursor hovers, as the pills do
    let face = card_face(m, p);
    let (fm, fpl) = (&*face, face.players[p]);
    let human = matches!(m.seats[p], Some(Dev::Keys | Dev::Pad(_))) || m.remote(p).is_some_and(|s| s.human());
    // an unjoined seat: an empty card, dashed and dim, its number and the join prompt in the middle; B434: a seat held
    // open for a device and an online seat waiting for a player too: no figure in either, it reads as an open seat
    // concept: 1P left the local roster with nobody else seated: every card open
    // F10: a cup's select keeps its computer player's card up while nobody's joined yet
    if m.seats[p] == Some(Dev::Open) || !active && (online || m.local_roster()) || m.local_roster() && m.humans() == 0 && !(m.tour.pick.is_some() && m.bot(p)) {
        open_seat(d, m, &s, at.card, p, !online || m.seats[p] == Some(Dev::Open));
        // F10: on a cup's select, the entrant the seat waits for
        if let Some(Some(name)) = m.tour_card_name(p) {
            let [x, y, w, h] = at.card;
            d.centred(&name, x + w / 2.0, y + h / 2.0 + 40.0 * PY, 28.0 * PY, hex(look::INK));
        }
        return;
    }
    // the card: the main menu's panel (B471: off-white in a dark outline), the outline dashed for a computer player
    if human || m.seats[p] == Some(Dev::Open) {
        ringed(d, at.card, 14.0, look::RIM, hex(look::INK), s.bg);
    } else {
        rounded(d, at.card, 14.0, s.bg, 128.0);
        dashed(d, at.card, 14.0, look::RIM, hex(look::INK), s.bg);
    }
    if mine {
        d.hit(at.card, pointer::Act::Grid(p));
    }

    // B422: the header band: the seat's colour across the card's top (a computer player's light), a big 1P–4P or the
    // player's own name (B371), the device or the computer's level, the side pill; F154a: one line, the character's
    // name only beside the thumbnail
    let solid = human || m.seats[p] == Some(Dev::Open);
    let device = match m.remote(p).filter(|s| s.human() && online) {
        Some(st) => m.net.room.as_ref().and_then(|r| r.names.get(&st.peer)).map_or("Online".to_string(), |n| n.clone()),
        None if m.seats[p] == Some(Dev::Open) => "Open".into(),
        // B573: a computer player's rank under its character, as on its online card and the confirm plate
        // F71f: a Human-like CPU's level in place of the stock CPU's rank
        None if let Some(l) = m.brain(p) => super::brain::card_words(p, l, super::brain::style_for(text, fm.who(p))),
        None if m.seats[p].is_none() && !fpl.random => com_line(fm, text, p),
        // F6: on Random with a costume picked, its rank where every disc character has the same for it
        None if let Some(line) = random_com_line(fm, text, p) => line,
        None => seat_name::seat_name(m, p, pads),
    };
    // F71f: arrows round a computer player's level line while a tap on it can change the brain
    let device = if mine && m.brain_open(p) { format!("< {device} >") } else { device };
    // F147: nothing of a character before a face is tapped
    let face_hidden = m.face_hidden(p);
    let name = match fm.who(p) {
        _ if face_hidden => "-".to_string(),
        _ if fpl.random => "Random".to_string(),
        _ if !active => "-".to_string(),
        Who::Mod(i) => m.mods[i].name.clone(),
        // B234: another machine's mod this one doesn't have: its own name over the donor's looks
        Who::Disc(ch) => fm.remote_mod_name(p).unwrap_or(CHAR_NAMES[ch]).to_string(),
    };
    // the side pill: "Swap teams" with the seat's own □ / X / Tab while its device can switch (doubles), else its side
    let swap = match m.seats[p] {
        // B522: online, a guest's too
        // B1149: the pill keeps its words with no key for the on-screen pad's seat on a phone worked by taps (`art_pad`),
        // nor the keyboard's (B1084)
        Some(dev @ Dev::Pad(e)) if m.team_switch(dev).is_some() || m.online_team(dev).is_some() => Some(m.art_pad(e).map(|e| legend::dev_style(Some(e)))),
        Some(Dev::Keys) if m.team_switch(Dev::Keys).is_some() || m.online_team(Dev::Keys).is_some() => Some((!super::title_bar::taps_only()).then(|| legend::dev_style(None))),
        _ => None,
    };
    // concept: a joined local player's ○ leaves its seat (1P's leaves the screen)
    let leave = m.seats[p].filter(|_| (online || m.local_roster()) && m.droppable(p) && !m.players[p].ready);
    let (side, swap) = match (swap, leave) {
        (Some(g), _) => ("Swap teams", g.map(|g| (g, MODE_GLYPH))),
        (None, Some(Dev::Pad(e))) => ("Leave", legend::button_glyph(GamepadButton::East).and_then(|i| m.art_pad(e).map(|e| (legend::dev_style(Some(e)), i)))),
        (None, Some(_)) => ("Leave", None),
        _ => ("", None),
    };
    // F33: 1P on another player's card: □ Remove, in place of their own pill
    let (side, swap) = super::card_remove::hint(m, p, !human).unwrap_or((side, swap));
    let _ = n;
    // concept: any seat this machine plays names itself, ready or not
    let naming = match m.seats[p] {
        _ if !m.name_hint() => None,
        Some(Dev::Keys) => Some((None, "N")),
        Some(Dev::Pad(e)) => Some((m.art_pad(e), "Start")),
        _ => None,
    };
    let icons = online && active && m.seats[p].is_some();
    let line = seat_band(d, &s, at.head, solid, p, m.player_name(p).as_deref(), &device, "", side, swap, false, naming, if icons { ICONS_W * PX } else { 0.0 });
    if mine && m.seats[p].is_some() {
        // B371: a tap on the seat's number or names opens the name picker
        let [hx, hy, hw, hh] = at.head;
        d.hit([hx, hy, hw * 0.6, hh], pointer::press(|k| k.name = true));
    }
    if mine && m.brain_open(p) {
        // F71f: a tap on a computer player's header steps its brain: left of the level line's middle back (its `<`
        // and the seat number), right of it on (its `>`, up to the header's end)
        let [hx, hy, hw, hh] = at.head;
        let mid = ((line.left + line.right) / 2.0).clamp(hx, hx + hw);
        d.hit([hx, hy, mid - hx, hh], pointer::press(|k| k.brain_back = true));
        d.hit([mid, hy, hx + hw - mid, hh], pointer::press(|k| k.brain = true));
    }

    // M128: the compact top: the thumbnail, the seat's number big and faint behind the figure
    // F136: drawn and dropped under the slim strip, which draws its own row (so the rest of the card reads the same
    // values from here): everything drawn from here to the grades is the band's, and goes with it
    let band_from = (d.out.len(), d.hits.len());
    // F154a: the play style and the skill tier along the thumbnail's foot, the figure clear above them
    let hidden = fpl.random || !active || face_hidden;
    let strip = if hidden { None } else { tier::strip_of(fm, text, p) };
    let [px, py, pw, ph] = at.preview;
    let lift = tier::height(d, strip, pw);
    let ph = ph - lift;
    rounded(d, at.preview, 10.0, s.tile, 128.0);
    let num = format!("{}P", p + 1);
    let big = (ph * 0.5).min(pw * 0.9 * 32.0 / d.width(&num, 32.0));
    let start = d.out.len();
    d.centred(&num, px + pw / 2.0, py + (ph - big) / 2.0, big, s.ring);
    d.out[start..].iter_mut().for_each(|q| q.alpha = 26.0);
    if active {
        if fpl.random {
            let fw = (pw - 8.0 * PX).min((ph - 8.0 * PY) * 92.0 / 68.0);
            d.q(C02, RANDOM_TILE, [px + (pw - fw) / 2.0, py + (ph - fw * 68.0 / 92.0) / 2.0, fw, fw * 68.0 / 92.0], WHITE, 128.0);
        } else {
            // M148: the model framed to fill the thumbnail
            d.q(Tex::Preview(p), super::previews::FIT, [px, py, pw, ph], WHITE, 128.0);
        }
        tier::draw(d, strip, at.preview);
    }
    if icons {
        // M95 (M120): online, this machine's platform and input after the header's device line, as the other players'
        // cards (not over the character)
        device_icons(d, *crate::device::CURRENT.lock().unwrap_or_else(|e| e.into_inner()), line, &s, solid);
    }
    // beside it: the character's name, the pills (they say the hand and costume), the grades
    let [ix, iy, iw, _] = at.info;
    let name_y = if c.wide { WIDE_NAME_Y } else { NAME_Y };
    let ns = NAME_S * PY;
    d.text(&ellipsis(d, &name, ns, iw), ix, iy + name_y * PY, ns, hex(look::INK));
    // the pills: the costume (L1 / R1) on the left, the hand (Select) on the right
    // B799: off a computer player's card face, the costume and hand of the cursor picking for it (what ✕ sets)
    let view = m.cursor_view(p);
    if m.touch_controls(p, mine) {
        touch_controls::controls(d, view.as_ref().unwrap_or(m), text, p, c.control_row(p));
    } else {
        pills(d, view.as_ref().unwrap_or(m), text, bind, p, at.pills, mine);
    }
    meters(d, if hidden { None } else { Some(super::played_grades::played(m, text, p, fm.who(p))) }, at.stats, METER_ROW);
    if c.slim {
        d.out.truncate(band_from.0);
        d.hits.truncate(band_from.1);
        if face_hidden {
            touch_band::tap_prompt(d, at.top, s.soft);
        } else {
            touch_band::strip(d, m, text, bind, p, at.top, &name, strip.and_then(|s| s.tier), mine);
        }
        if icons {
            device_icons(d, *crate::device::CURRENT.lock().unwrap_or_else(|e| e.into_inner()), line, &s, solid);
        }
    }

    // B481: a computer player a device here can take over: the join bar across its thumbnail and stats
    if let Some(style) = join_glyph(m, p) {
        join_bar(d, style, at.top);
    }

    // B382: the grid: the lines on view, a heading per section, the tiles this player's darker with a rim in the
    // seat's colour (the same character in its other section filled, without the rim)
    let v = m.view(p);
    // B799: a computer player's tile is its card's; the cursor of the human picking for it roams apart
    let (mine_cell, mine_at) = (m.grid_cell(p), m.grid_place(p, &v.secs));
    // F147: no tag for a player who hasn't tapped a face yet
    let active_at: Vec<Option<usize>> = (0..n).map(|q| if is_active(m, n, q) && !m.face_hidden(q) { m.grid_place(q, &v.secs) } else { None }).collect();
    let (heads, tiles) = c.laid(p, &v);
    // B425: with no mods at all, 1P's first heading on view ends in a ghost chip that opens the mod store (M148: the
    // section rail it ended is gone)
    for (i, (k, mut rect)) in heads.into_iter().enumerate() {
        if i == 0 && m.store_chip(p) {
            let [hx, hy, hw, hh] = rect;
            let gap = 8.0 * PX;
            let labels: Vec<f32> = GET_MORE.iter().map(|l| more_w(d, l)).collect();
            let l = more_label(heading_w(d, &v.secs[k]), hw, gap, &labels);
            let gw = labels[l];
            let chip = [hx + hw - gw, hy, gw, hh];
            get_more(d, GET_MORE[l], chip, &s);
            d.hit(chip, pointer::Act::Store(p));
            rect[2] = (hw - gw - gap).max(0.0);
        }
        heading(d, &v.secs[k], rect, &s);
        d.hit(rect, pointer::Act::Section(p, k));
    }
    let foot = at.grid[1] + at.grid[3];
    // a ready player's pick is locked in: the grid dims under it and its tile is drawn last, over the dim
    let mut locked = None;
    for (k, cell, hit) in tiles {
        // B426: a row peeking under the last whole line comes cut at the grid's foot: drawn whole, then cut
        let rect = [hit[0], hit[1], c.tile[0], c.tile[1]];
        let n0 = d.out.len();
        let on = active && Some(k) == mine_at && !face_hidden;
        if on && pl.ready {
            locked = Some((k, cell, hit, rect));
            continue;
        }
        if on {
            // B422: the cursor's tile filled in the seat's colour
            rounded(d, rect, 10.0, s.ring, 128.0);
        } else if active && cell == mine_cell && !face_hidden {
            rounded(d, rect, 10.0, s.sel, 128.0);
        } else {
            rounded(d, rect, 10.0, s.tile, 128.0);
        }
        // F22: a character the Challenge / Gauntlet doesn't allow greys as a full one
        let full = active && (m.full(p, cell) || m.contest_barred(p, cell));
        let inset = if on { 5.0 } else { 3.0 };
        let [cx, cy, cw, ch] = rect;
        let (tex, src) = tile_face(cell);
        d.q(tex, src, [cx + inset * PX, cy + inset * PY, cw - 2.0 * inset * PX, ch - 2.0 * inset * PY], if full { [45.0; 3] } else { WHITE }, if active { 128.0 } else { 70.0 });
        d.out.last_mut().unwrap().round = [(10.0 - inset) * PX; 4];
        if let Some(w) = cell && m.favorite(w) {
            fav_star(d, rect);
        }
        // B422: a 1P–4P tag for each player whose cursor is on this tile (this column's own and the others')
        let on_it: Vec<usize> = (0..n).filter(|&q| active_at[q] == Some(k)).collect();
        tags(d, rect, &on_it);
        cut(d, n0, foot);
        d.hit(hit, pointer::Act::Cell(p, k));
        if on && !pl.random && cell.is_some() && m.driven(pointer::device(m, pads)) == Some(p) {
            favorite_tap(d, m, rect, hit, cell);
        }
    }
    if let Some((k, cell, hit, rect @ [cx, cy, cw, ch])) = locked {
        rounded(d, at.grid, 10.0, hex(look::INK), 56.0);
        let n0 = d.out.len();
        // the locked tile: a thick ring in the seat's colour round a white well, the face whole
        ringed(d, rect, 10.0, 4.0, s.ring, WHITE);
        let inset = 6.0;
        let (tex, src) = tile_face(cell);
        d.q(tex, src, [cx + inset * PX, cy + inset * PY, cw - 2.0 * inset * PX, ch - 2.0 * inset * PY], WHITE, 128.0);
        d.out.last_mut().unwrap().round = [(10.0 - inset) * PX; 4];
        let on_it: Vec<usize> = (0..n).filter(|&q| active_at[q] == Some(k)).collect();
        tags(d, rect, &on_it);
        cut(d, n0, foot);
        d.hit(hit, pointer::Act::Cell(p, k));
    }
    // B423: lines off view: the grid's cut edge fades into the card, a pill names what's there (a tap pages)
    peek(d, &v, c.cols, &s, at.grid, p);
    // the scroll bar: its thumb the lines on view over all of them
    let total = v.lines.len();
    let [bx, by, bw, bh] = at.bar;
    rounded(d, at.bar, 3.0, s.well, 128.0);
    let thumb = (bh * (v.end - v.top) as f32 / total.max(1) as f32).min(bh).max(12.0 * PY);
    let ty = by + (bh - thumb) * v.top as f32 / c.last_top(&v.lines).max(1) as f32;
    rounded(d, [bx, ty, bw, thumb], 3.0, s.ring, 128.0);

    // the footer: where the tile is in its tab and the whole cast (B424), without the tab's name if that won't fit;
    // M128: "Ready!" in a pill at its right end
    // B616: the local confirm screen's handicap stepper, the footer stepped down to fit it
    if super::handicap::stepper(d, m, bind, p, at.foot, &tabs::foot(view.as_ref().unwrap_or(m), p), s.soft) {
        return;
    }
    let [fx, fy, mut fw, fh] = at.foot;
    if pl.ready {
        let (rs, rw) = (13.0 * PY, 64.0 * PX);
        rounded(d, [fx + fw - rw, fy, rw, fh], 10.0, hex(0xffd23f), 128.0);
        d.centred("Ready!", fx + fw - rw / 2.0, fy + (fh - rs) / 2.0, rs, hex(BG));
        fw -= rw + 8.0 * PX;
    }
    fw -= touch_band::confirm(d, m, &s, p, at.foot, mine);
    fw = super::handicap::pill(d, m, p, [fx, fy, fw, fh]);
    let fs = 12.0 * PY;
    let [long, short] = tabs::foot(view.as_ref().unwrap_or(m), p);
    let mut line = if d.width(&long, fs) <= fw { long } else { short };
    // F154c: beside a touch card's Confirm, the place alone ("5 of 15") where the cast's size has no room
    if d.width(&line, fs) * 0.75 > fw && let Some((place, _)) = line.split_once(" · ") {
        line = place.to_string();
    }
    // B1161: left out where the button leaves no room to read it (squeezed past three quarters)
    if d.width(&line, fs) * 0.75 > fw {
        return;
    }
    let lw = d.width(&line, fs).min(fw);
    d.label(&line, fx + lw / 2.0, fy + (fh - fs) / 2.0, fs, lw, s.soft);
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod touch_band_tests;
#[cfg(test)]
mod touch_tap_tests;
#[cfg(test)]
mod pad_tests;
#[cfg(test)]
mod ios_tests;

/// B1008: the favorite star's corner of the pointer's column's cursor tile `rect` (within its hit `hit`): a tap there
/// is △, the favorite in or out. Not a favorite yet, a faint star shows where while the mouse is in use.
fn favorite_tap(d: &mut Draw, m: &Menu, rect @ [x, y, w, _]: [f32; 4], hit: [f32; 4], cell: Option<Who>) {
    let s = (w * 0.34).clamp(12.0, 22.0) + 6.0;
    let top = y.max(hit[1]);
    if top + s > hit[1] + hit[3] {
        return;
    }
    if !cell.is_some_and(|c| m.favorite(c)) && !pointer::MOUSE_IDLE.load(std::sync::atomic::Ordering::Relaxed) {
        let start = d.out.len();
        fav_star(d, rect);
        d.out[start..].iter_mut().for_each(|q| q.alpha = 50.0);
    }
    d.hit([x + w - s, top, s, s], pointer::press(|k| k.card = true));
}

/// F132: a favorite's badge in a tile's top-right corner: the gold star icon over a dark rim.
fn fav_star(d: &mut Draw, [x, y, w, _]: [f32; 4]) {
    use super::ui_icons::UiIcon;
    let s = (w * 0.34).clamp(12.0, 22.0);
    let (sx, sy) = (x + w - s - 1.0, y + 1.0);
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        d.ui_icon(UiIcon::Favorite, [sx + dx * 1.5, sy + dy * 1.5, s], hex(look::INK), 128.0);
    }
    d.ui_icon(UiIcon::Favorite, [sx, sy, s], GOLD, 128.0);
}
