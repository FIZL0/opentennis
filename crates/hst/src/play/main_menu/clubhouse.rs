//! F22: the Clubhouse main menu (concept K3, round 2, approved 2026-11-30). A sky that follows the local hour
//! (morning, day, sunset, night) behind the disc's court photo, softened and slowly panning; the main rows as big colour
//! tiles in two columns, each with a mascot peeking over its top and its tagline wrapped under its name; the chosen tile
//! rimmed in gold, its mascot up and rocking with a greeting in a bubble, a ball hopping along its top (arcing across
//! when the choice moves). A press squashes the tile before it opens. On the right the player card: the saved names in
//! turn, your favorite character (else the last one played) live in 3D, the Challenge and Gauntlet numbers, and the
//! original's Data > Stats rows we don't count yet. A tip ticker along the foot, Quit under it.
//!
//! The rows and what ✕ does are `home.rs`'s (`main_rows`, `main_step`); up / down walk them as before, left / right
//! jump to the other column. `HST_MAIN_STYLE=list` brings the old list back; `HST_CLUB_HOUR=18` picks the sky's hour
//! (for shots), `HST_CLUB_RAW=1` shows the court photo untreated.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

use super::home::{Row, para};
use super::{Anchor, Dev, Draw, Effect, GRID, Menu, Press, Screen, Tex, Text, WHITE, Who, pointer};

const INK: [f32; 3] = [15.0; 3];
const GOLD: [f32; 3] = [128.0, 112.0, 30.0];
/// How long a pressed tile squashes before its row opens (s).
const PRESS: f32 = 0.14;
/// How long the ball takes to arc from the last chosen tile to the new one (s).
const ARC: f32 = 0.4;
/// The gap between tiles, a tile's width.
const GAP: f32 = 10.0;
const TILE_W: f32 = 170.0;

/// The Clubhouse's moving parts: the ball's last tile and when the choice moved (set while drawing), and a tile's
/// press waiting for its squash.
#[derive(Debug, Default)]
pub(super) struct Club {
    /// The chosen row last drawn (+1; 0 none yet).
    seen: AtomicU32,
    /// The row the ball arcs from (+1; 0 none) and the clock when it left (bits of f32 in the low half).
    hop: AtomicU64,
    /// The press: who pressed, the row, seconds since.
    press: Option<(Dev, usize, f32)>,
    /// The press's ✕ going through to `main_step` now.
    firing: bool,
    /// The live menu runs: presses wait for their squash (tests' presses open at once).
    live: bool,
}

impl Clone for Club {
    fn clone(&self) -> Self {
        Club { seen: AtomicU32::new(self.seen.load(Relaxed)), hop: AtomicU64::new(self.hop.load(Relaxed)), press: self.press, firing: self.firing, live: self.live }
    }
}

/// Whether the main screen is the Clubhouse (not `HST_MAIN_STYLE=list`).
pub(super) fn on() -> bool {
    static LIST: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("HST_MAIN_STYLE").is_ok_and(|s| s == "list"));
    !*LIST
}

/// Whether the player card's 3D preview is up (`previews.rs` draws it on the main screen).
pub(super) fn card_shown(m: &Menu) -> bool {
    on() && m.screen == Screen::Main && !m.saved.open
}

impl Menu {
    /// The player card's character: the first favorite on the roster, else 1P's last pick.
    pub(super) fn card_who(&self) -> (Who, bool) {
        match self.roster().into_iter().flatten().find(|&w| self.favorite(w)) {
            Some(w) => (w, true),
            None => (self.pick(0).0, false),
        }
    }

    /// The character preview `p` draws: on the main screen the player card's, else player `p`'s pick.
    pub(super) fn preview_pick(&self, p: usize) -> (Who, usize) {
        if card_shown(self) && p == 0 { (self.card_who().0, 0) } else { self.pick(p) }
    }

    /// A main-screen press the tiles take: ←→ to the other column; ✕ squashes the tile first (`club_due` opens it).
    /// True when handled here.
    pub(super) fn club_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if !on() {
            return false;
        }
        if self.club.press.is_some() {
            return true;
        }
        let rows = self.main_rows();
        let sel = self.sel.min(rows.len() - 1);
        if k.left || k.right {
            let n = shown(&rows).len();
            let lines = n.div_ceil(2);
            if let Some(t) = shown(&rows).iter().position(|&(i, _)| i == sel) {
                let (col, line) = (t / lines, t % lines);
                let other = if col == 0 { lines + line.min(n.saturating_sub(lines + 1)) } else { line };
                if other != t && other < n {
                    self.sel = shown(&rows)[other].0;
                    out.push(Effect::Sound(0));
                }
            }
            return true;
        }
        if k.ok && std::mem::take(&mut self.club.firing) {
            return false;
        }
        if k.ok && self.club.live && rows.get(sel).is_some_and(|&r| r != Row::Quit) {
            self.club.press = Some((dev, sel, 0.0));
            return true;
        }
        false
    }

    /// Each frame (the live menu): a pressed tile's ✕, due once its squash has played.
    pub(super) fn club_due(&mut self, dt: f32) -> Option<(Dev, Press)> {
        self.club.live = true;
        let (dev, row, t) = self.club.press?;
        if self.screen != Screen::Main {
            self.club.press = None;
            return None;
        }
        if t + dt < PRESS {
            self.club.press = Some((dev, row, t + dt));
            return None;
        }
        self.club.press = None;
        self.club.firing = true;
        self.sel = row;
        Some((dev, Press { ok: true, ..Default::default() }))
    }
}

fn name(r: Row) -> &'static str {
    match r {
        Row::Continue => "Continue",
        Row::Rematch => "Rematch",
        Row::Local => "Play",
        Row::Gauntlet => "Gauntlet",
        Row::Challenge => "Challenge",
        Row::Online => "Online",
        Row::Mods => "Mods",
        Row::Settings => "Settings",
        Row::Extras => "Extras",
        Row::ModUpdates => "Update mods",
        Row::Update => "Update",
        Row::Quit if cfg!(target_arch = "wasm32") => "Back to launcher",
        Row::Quit => "Quit",
    }
}

/// A tile's line under its name: the saved match, the rematch, the update counts where the row has them.
fn tagline(m: &Menu, text: &Text, r: Row) -> String {
    match r {
        Row::Continue => m.newest_save().map_or("Pick the saved match up where you left it".into(), |c| m.save_line(&c.head)),
        Row::Rematch => m.rematch_lines(text).0,
        Row::Local => "Singles, doubles or a cup with friends".into(),
        Row::Gauntlet => "One loss ends the run. How high can you climb?".into(),
        Row::Challenge => "Beat the classes, unlock players and courts".into(),
        Row::Online => "Find a match over the internet".into(),
        Row::Mods if super::mods_screen::reload_due(m) => "New mods are in: reload to play them".into(),
        Row::Mods => "New players, courts and looks".into(),
        Row::Settings => "Display, sound, controls".into(),
        Row::Extras => "Credits and support".into(),
        Row::ModUpdates => match super::mods_screen::updating(m) {
            (n, going) if going == n => format!("Updating {n} mod{}...", if n == 1 { "" } else { "s" }),
            (1, _) => "1 mod has an update".into(),
            (n, _) => format!("{n} mods have updates"),
        },
        Row::Update => "A new version is out".into(),
        Row::Quit => String::new(),
    }
}

fn hue(r: Row) -> [f32; 3] {
    match r {
        Row::Continue | Row::Rematch => [70.0, 100.0, 125.0],
        Row::Local => [125.0, 70.0, 45.0],
        Row::Gauntlet => [110.0, 45.0, 60.0],
        Row::Challenge => [60.0, 100.0, 50.0],
        Row::Online => [50.0, 80.0, 120.0],
        Row::Mods => [100.0, 60.0, 115.0],
        Row::Settings => [80.0, 80.0, 90.0],
        _ => [110.0, 95.0, 40.0],
    }
}

/// A row's mascot: a stock character each (their face icon), the same whichever rows are up.
fn mascot(r: Row) -> Who {
    Who::Disc(GRID[(r as usize * 5 + 1) % GRID.len()].0)
}

/// The faces the main screen draws (`home::faces` loads them).
pub(super) fn faces(m: &Menu) -> Vec<Who> {
    if !on() {
        return Vec::new();
    }
    let mut v: Vec<Who> = m.main_rows().into_iter().map(mascot).collect();
    v.push(m.card_who().0);
    v
}

/// What the chosen tile's mascot says.
fn greeting(r: Row) -> &'static str {
    match r {
        Row::Local => "Let's play!",
        Row::Challenge => "Think you can beat me?",
        Row::Gauntlet => "How far can you go?",
        Row::Online => "Someone's waiting!",
        Row::Mods => "New faces in town!",
        Row::Settings => "Tweak away!",
        Row::Continue => "Where were we?",
        Row::Rematch => "Again? You're on!",
        _ => "Hi there!",
    }
}

const TIPS: &str = "Lobs show a yellow marker where they land   -   Challenge losses make the next try easier   -   \
Doubles: your partner covers the other half   -   Press Select on the character select to swap hands   -   \
Mark a favorite on the character select and it leads your player card   -   ";

/// The tiles shown (Quit has its own pill): each with its place in `main_rows`.
fn shown(rows: &[Row]) -> Vec<(usize, Row)> {
    rows.iter().copied().enumerate().filter(|(_, r)| *r != Row::Quit).collect()
}

/// Whether ←→ move on the main screen now (the chosen row is a tile), for the legend.
pub(super) fn moves(m: &Menu) -> bool {
    on() && m.main_rows().get(m.sel).is_some_and(|&r| r != Row::Quit)
}

/// The player card's width, its height with the original's stats rows, and without them (less: no card).
const CARD_W: f32 = 236.0;
const CARD_FULL: f32 = 318.0;
const CARD_SHORT: f32 = 226.0;

/// Where the Clubhouse's parts go on a view.
struct Lay {
    /// The view's edges (left, top, right, foot).
    view: [f32; 4],
    tab: [f32; 4],
    /// Each shown tile's box, the left column top to bottom first.
    tiles: Vec<[f32; 4]>,
    /// The player card's box, and whether the original's stats rows fit in it.
    card: Option<([f32; 4], bool)>,
    /// The ticker's top, when there is room for it.
    ticker: Option<f32>,
    /// Quit's top left.
    quit: [f32; 2],
}

/// The layout for `n` tiles on `view` (`Grid::view`): two columns of tiles where they fit across (else one), the card
/// beside them on a wide enough view or under them on a tall one (none where neither has room), the ticker and Quit
/// along the foot. A short view takes the mascots' headroom first, then the ticker, then the tiles' taglines; the
/// words keep their size throughout.
fn lay(view: [f32; 4], n: usize) -> Lay {
    let [l0, t0, r0, b0] = view;
    let (l, r, b) = (l0 + 12.0, r0 - 12.0, b0 + 8.0);
    let w = r - l;
    let (quit_y, ticker_y) = (b - 30.0, b - 60.0);
    let n = n.max(1);
    let cols = if w >= 2.0 * TILE_W + GAP { 2 } else { 1 };
    let lines = n.div_ceil(cols);
    let fit = |top: f32, foot: f32| (foot - top - GAP * (lines - 1) as f32) / lines as f32;
    let roomy = [(96.0, true), (60.0, true)].into_iter().find_map(|(head, ticker)| {
        let th = fit(t0 + head, ticker_y - 8.0).min(60.0);
        (th >= 50.0).then_some((t0 + head, th, ticker))
    });
    // no ticker: tiles no taller than the roomy ones were, so the taglines only ever go as the view shrinks
    let (top, th, ticker) = roomy.unwrap_or_else(|| (t0 + 60.0, fit(t0 + 60.0, quit_y - 8.0).clamp(24.0, 50.0), false));
    let foot = if ticker { ticker_y - 8.0 } else { quit_y - 8.0 };
    let block = cols as f32 * TILE_W + GAP * (cols - 1) as f32;
    let (x0, card) = if w >= block + 12.0 + CARD_W {
        let spare = w - block - 12.0 - CARD_W;
        let h = (foot + 6.0 - (t0 + 58.0)).min(CARD_FULL);
        (l + spare * 0.15, (h >= CARD_SHORT).then_some(([r - CARD_W - spare * 0.15, t0 + 58.0, CARD_W, h], h >= CARD_FULL)))
    } else {
        let y = top + lines as f32 * (th + GAP) + 8.0;
        let h = (foot - y).min(CARD_FULL);
        (l + (w - block) / 2.0, (h >= CARD_SHORT).then_some(([l + (w - CARD_W) / 2.0, y, CARD_W, h], h >= CARD_FULL)))
    };
    let mut tiles: Vec<[f32; 4]> = (0..n).map(|t| [x0 + (t / lines) as f32 * (TILE_W + GAP), top + (t % lines) as f32 * (th + GAP), TILE_W, th]).collect();
    // a tall view (a phone held up): tiles and card down to the middle of the room under the tab
    let bottom = tiles.iter().chain(card.iter().map(|c| &c.0)).map(|r| r[1] + r[3]).fold(0.0, f32::max);
    let dy = ((foot - bottom) / 2.0).max(0.0);
    tiles.iter_mut().for_each(|r| r[1] += dy);
    let card = card.map(|([x, y, w, h], full)| ([x, y + dy, w, h], full));
    Lay { view: [l0, t0, r0, b0 + 16.0], tab: [l, t0 + 10.0, 150.0, 34.0], tiles, card, ticker: ticker.then_some(ticker_y), quit: [l, quit_y] }
}

/// Cuts the quads drawn since `from` to `rect` (pictures and words keep their place: the source is cut alike), dropping
/// those wholly outside.
fn clip(d: &mut Draw, from: usize, [l, t, r, b]: [f32; 4]) {
    let mut k = from;
    while k < d.out.len() {
        let q = &mut d.out[k];
        let [x, y, w, h] = q.dst;
        let (x1, y1, x2, y2) = (x.max(l), y.max(t), (x + w).min(r), (y + h).min(b));
        if x2 <= x1 || y2 <= y1 {
            d.out.remove(k);
            continue;
        }
        if (x1, y1, x2, y2) != (x, y, x + w, y + h) {
            let [sx, sy, sw, sh] = q.src;
            let (fx, fy) = (sw / w, sh / h);
            q.src = [sx + (x1 - x) * fx, sy + (y1 - y) * fy, (x2 - x1) * fx, (y2 - y1) * fy];
            q.dst = [x1, y1, x2 - x1, y2 - y1];
        }
        k += 1;
    }
}

/// The main screen as the Clubhouse.
pub(super) fn layout(d: &mut Draw, m: &Menu, text: &Text, pads: usize) {
    let rows = m.main_rows();
    let sel = m.sel.min(rows.len() - 1);
    let lay = lay(m.grid.view, shown(&rows).len());
    let t = d.clock;
    let hour = hour(t);
    let (top, low, wash, hello) = time_of_day(hour);
    backdrop(d, m, lay.view, t, top, low, wash);
    tiles(d, m, text, &rows, sel, &lay, t);
    if let Some((rect, full)) = lay.card {
        card(d, m, rect, full, t, hello);
    }
    if let Some(y) = lay.ticker {
        ticker(d, lay.view, y, t);
    }
    // the tab, top left (the original's yellow Main Menu); Back for the pointer, as the other screens' title tabs
    d.anchor = Anchor::Centre;
    let [x, y, w, h] = lay.tab;
    d.pill_at(lay.tab, [INK, WHITE, [128.0, 110.0, 20.0]], 128.0);
    d.label("Main Menu", x + w / 2.0, y + 6.0, 22.0, w - 20.0, INK);
    d.hit([x, y, w, h], pointer::press(|k| k.back = true));
    header(d, m, pads);
    // Quit along the foot, bottom left
    if let Some(i) = rows.iter().position(|&r| r == Row::Quit) {
        let on = i == sel;
        let label = name(Row::Quit);
        let [x, y] = lay.quit;
        let rect = [x, y, d.width(label, 18.0) + 36.0, 30.0];
        d.pill_at(rect, [INK, if on { GOLD } else { [80.0, 70.0, 90.0] }, if on { GOLD } else { [96.0, 84.0, 108.0] }], if on { 128.0 } else { 110.0 });
        d.text(label, x + 18.0, y + 6.0, 18.0, if on { INK } else { WHITE });
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
    }
}

/// The header's right: pads and disc, the build's version under it (as the list menu's).
fn header(d: &mut Draw, m: &Menu, pads: usize) {
    d.anchor = Anchor::Sides;
    let head = format!("{pads} pad{}  -  Disc: {}", if pads == 1 { "" } else { "s" }, super::disc_text::serial());
    let room = 640.0 + 2.0 * m.grid.extra - 16.0 - 180.0;
    let size = |d: &Draw, s: &str, size: f32| size * (room / d.width(s, size).max(1.0)).min(1.0);
    let hs = size(d, &head, 14.0);
    let w = d.width(&head, hs);
    d.outlined(|d| d.text(&head, 624.0 - w, 16.0, hs, WHITE));
    let version = super::home::version();
    let vs = size(d, &version, 10.0);
    let w = d.width(&version, vs);
    d.outlined(|d| d.text(&version, 624.0 - w, 34.0, vs, WHITE));
    d.anchor = Anchor::Centre;
}

/// The hour's sky, opaque, then the disc's court photo (568x256: soft at 1080p) over it, slowly panning, as a few
/// offset see-through taps: a soft backdrop tinted by the sky rather than a blurry picture (the splash's trick).
fn backdrop(d: &mut Draw, m: &Menu, view: [f32; 4], t: f32, top: [f32; 3], low: [f32; 3], wash: f32) {
    let [l, v0, r, v1] = view;
    d.anchor = Anchor::Centre;
    // fine steps: 12 showed bands
    let n = 96;
    let step = (v1 - v0) / n as f32;
    for k in 0..n {
        let f = k as f32 / (n - 1) as f32;
        let c = [0, 1, 2].map(|i| top[i] + (low[i] - top[i]) * f);
        d.q(Tex::Solid, [0.0; 4], [l, v0 + step * k as f32, r - l, (step + 1.0).min(v1 - v0 - step * k as f32)], c, 128.0);
    }
    // the photo a little wider than the view, panning, cut to it
    let pan = (t * 0.15).sin() * 20.0;
    let rect = [l - 40.0 + pan, v0, r - l + 80.0, v1 - v0];
    let from = d.out.len();
    if std::env::var("HST_CLUB_RAW").is_ok() {
        super::court_picture(d, m, 3, rect);
    } else {
        for (j, [dx, dy]) in [[0.0, 0.0], [5.0, 0.0], [-5.0, 0.0], [0.0, 5.0], [0.0, -5.0]].into_iter().enumerate() {
            let n = d.out.len();
            super::court_picture(d, m, 3, [rect[0] + dx, rect[1] + dy, rect[2], rect[3]]);
            d.out[n..].iter_mut().for_each(|q| q.alpha = (128.0 - wash) / (j + 1) as f32);
        }
    }
    clip(d, from, view);
}

/// The tiles, the chosen one's ball and its mascot's greeting.
fn tiles(d: &mut Draw, m: &Menu, text: &Text, rows: &[Row], sel: usize, lay: &Lay, t: f32) {
    let shown = shown(rows);
    let rects = lay.tiles.as_slice();
    let [l0, t0, r0, _] = lay.view;
    let press = m.club.press.map(|(_, row, s)| (row, (s / PRESS).min(1.0)));
    let mut chosen = None;
    for (&(i, row), &[x, y, w, h]) in shown.iter().zip(rects) {
        let on = i == sel;
        let grow = if on { 8.0 } else { 0.0 };
        // a press squashes the tile (wider, lower) and lets it spring back
        let squash = press.filter(|p| p.0 == i).map_or(0.0, |(_, f)| (f * std::f32::consts::PI).sin());
        let (sw, sh) = (grow + 10.0 * squash, grow - 12.0 * squash);
        let [x, y, w, h] = [x - sw / 2.0, y - sh / 2.0, w + sw, h + sh];
        if on {
            d.pill_at([x - 6.0, y - 6.0, w + 12.0, h + 12.0], [GOLD, GOLD, GOLD], 70.0 + 30.0 * (t * 3.0).sin().abs());
        }
        d.box3([x, y, w, h], 14.0, [Some(INK), Some(if on { GOLD } else { WHITE }), Some(hue(row))], 128.0);
        let size = (if on { 24.0f32 } else { 21.0 }).min(h - 12.0);
        d.outlined(|d| d.text(name(row), x + 12.0, y + 6.0, size, WHITE));
        // the line wraps to two under the name (one or none on a lower tile), clear of the mascot
        let lines = ((h - 12.0 - size) / 12.8).floor().clamp(0.0, 2.0) as usize;
        if lines > 0 {
            para(d, &tagline(m, text, row), x + 12.0, y + h - 4.0 - 12.8 * lines as f32, w - 24.0, 9.5, lines, [122.0; 3]);
        }
        // the mode's mascot peeking over the tile's top right; the chosen one pops up and rocks
        let (fs, lift, rock) = if on { (54.0, 10.0 + (t * 5.0).sin().abs() * 6.0, (t * 7.0).sin() * 0.18) } else { (32.0, 0.0, 0.0) };
        d.q(Tex::Icon(mascot(row)), [0.0, 0.0, 64.0, 64.0], [x + w - fs - 4.0, y - fs * 0.5 - lift, fs, fs], WHITE, 128.0);
        if let Some(q) = d.out.last_mut() {
            q.angle = rock;
        }
        d.hit([x, y, w, h], pointer::Act::Row(i, pointer::OK));
        if on {
            chosen = Some(([x, y, w, h], row, fs, lift, x + w / 2.0 < (l0 + r0) / 2.0));
        }
    }
    let Some(([x, y, w, _], row, fs, lift, left)) = chosen else { return };
    // the ball: arcs over from the last chosen tile, then hops along this one's top, its shadow squashing under it
    let ball_at = |[x, y, w, _]: [f32; 4], t: f32| {
        let ph = (t * 1.6).fract();
        let along = if ((t * 0.8) as u32).is_multiple_of(2) { ph } else { 1.0 - ph };
        [x + 10.0 + (w - fs - 40.0).max(0.0) * along, y - 14.0 - (ph * std::f32::consts::PI).sin() * 26.0, y - 14.0]
    };
    let seen = m.club.seen.swap(sel as u32 + 1, Relaxed);
    if seen != 0 && seen != sel as u32 + 1 {
        m.club.hop.store(((seen as u64) << 32) | u64::from(t.to_bits()), Relaxed);
    }
    let hop = m.club.hop.load(Relaxed);
    let (from, left_at) = (((hop >> 32) as usize).wrapping_sub(1), f32::from_bits(hop as u32));
    let here = [x, y, w, 0.0];
    let [bx, by, ground] = match shown.iter().position(|&(i, _)| i == from).map(|k| rects[k]) {
        Some(r) if hop != 0 && t - left_at < ARC => {
            let f = (t - left_at) / ARC;
            let ([ax, ay, _], [zx, zy, zg]) = (ball_at(r, left_at), ball_at(here, t));
            let height = 60.0 + 0.25 * ((zx - ax).abs() + (zy - ay).abs());
            [ax + (zx - ax) * f, ay + (zy - ay) * f - (f * std::f32::consts::PI).sin() * height, zg]
        }
        _ => ball_at(here, t),
    };
    let by = by.max(t0 + 14.0);
    let ball = [96.0, 120.0, 30.0];
    let air = ((ground - by) / 26.0).clamp(0.0, 1.0);
    d.q(Tex::Solid, [0.0; 4], [bx + 2.0 + 3.0 * air, ground + 11.0, 14.0 - 6.0 * air, 3.0], INK, 60.0);
    d.pill_at([bx, by - 12.0, 22.0, 22.0], [INK, ball, ball], 128.0);
    // the mascot's greeting in a bubble beside it, towards the middle
    let g = greeting(row);
    let gw = d.width(g, 13.0) + 20.0;
    let gx = (if left { x + w + 2.0 } else { x + w - fs - 8.0 - gw }).clamp(l0 + 2.0, (r0 - 2.0 - gw).max(l0 + 2.0));
    let gy = (y - fs * 0.5 - lift + 2.0).max(t0 + 2.0);
    d.box3([gx, gy, gw, 24.0], 10.0, [Some(INK), Some(INK), Some(WHITE)], 128.0);
    d.text(g, gx + 10.0, gy + 5.0, 13.0, INK);
}

/// The tips along the foot, crawling right to left across the view.
fn ticker(d: &mut Draw, [l, v0, r, v1]: [f32; 4], y: f32, t: f32) {
    d.anchor = Anchor::Centre;
    d.q(Tex::Solid, [0.0; 4], [l, y, r - l, 24.0], [20.0, 25.0, 45.0], 120.0);
    d.q(Tex::Solid, [0.0; 4], [l, y, r - l, 2.0], GOLD, 128.0);
    let w = d.width(TIPS, 14.0);
    let x0 = l - (t * 40.0) % w;
    let from = d.out.len();
    let mut k = 0.0;
    while x0 + w * k < r {
        d.text(TIPS, x0 + w * k, y + 5.0, 14.0, WHITE);
        k += 1.0;
    }
    clip(d, from, [l, v0, r, v1]);
}

/// The hour the sky follows: `HST_CLUB_HOUR` (for shots), else the local clock's (read again every half minute).
fn hour(clock: f32) -> f32 {
    static AT: AtomicU64 = AtomicU64::new(u64::MAX);
    static FIXED: std::sync::LazyLock<Option<f32>> = std::sync::LazyLock::new(|| std::env::var("HST_CLUB_HOUR").ok().and_then(|h| h.parse().ok()));
    if let Some(h) = *FIXED {
        return h;
    }
    let was = AT.load(Relaxed);
    let (read, h) = (f32::from_bits((was >> 32) as u32), f32::from_bits(was as u32));
    if was != u64::MAX && (clock - read).abs() < 30.0 {
        return h;
    }
    let h = local_hour();
    AT.store((u64::from(clock.to_bits()) << 32) | u64::from(h.to_bits()), Relaxed);
    h
}

/// The local time of day, in hours.
#[cfg(not(target_arch = "wasm32"))]
fn local_hour() -> f32 {
    use chrono::Timelike;
    let now = chrono::Local::now();
    now.hour() as f32 + now.minute() as f32 / 60.0
}

#[cfg(target_arch = "wasm32")]
fn local_hour() -> f32 {
    let now = js_sys::Date::new_0();
    now.get_hours() as f32 + now.get_minutes() as f32 / 60.0
}

/// Sky top, sky low and the photo's wash for the hour, and the card's hello: morning blue, midday bright, sunset
/// orange, night navy.
fn time_of_day(h: f32) -> ([f32; 3], [f32; 3], f32, &'static str) {
    match h as u32 {
        5..=10 => ([60.0, 95.0, 128.0], [120.0, 115.0, 90.0], 60.0, "Good morning!"),
        11..=16 => ([50.0, 90.0, 128.0], [110.0, 125.0, 128.0], 40.0, "Lovely day for it!"),
        17..=19 => ([125.0, 75.0, 30.0], [60.0, 30.0, 70.0], 75.0, "One more before dark?"),
        _ => ([10.0, 15.0, 40.0], [40.0, 30.0, 70.0], 90.0, "Night match under the lights!"),
    }
}

/// The player card: the name, your character turning in 3D, what we keep, and the original's stats rows (F23: the
/// name's career stats).
/// `full`: the original's rows fit too.
fn card(d: &mut Draw, m: &Menu, [cx, cy, cw, ch]: [f32; 4], full: bool, t: f32, hello: &str) {
    d.box3([cx, cy, cw, ch], 16.0, [Some(INK), Some(WHITE), Some([118.0, 112.0, 100.0])], 128.0);
    // the names saved (names.txt) take turns on the card, every 5 s
    let names: Vec<&str> = m.names.saved.iter().map(String::as_str).take(4).collect();
    let k = if names.is_empty() { 0 } else { (t / 5.0) as usize % names.len() };
    let who = names.get(k).copied().unwrap_or("Player 1");
    d.box3([cx + 8.0, cy + 8.0, cw - 16.0, 34.0], 10.0, [Some(INK), None, Some([40.0, 60.0, 100.0])], 128.0);
    d.label(who, cx + cw / 2.0, cy + 14.0, 22.0, cw - 60.0, WHITE);
    if names.len() > 1 {
        let dots = names.len() as f32;
        for j in 0..names.len() {
            let on = j == k;
            d.pill_at([cx + cw / 2.0 - dots * 6.0 + j as f32 * 12.0, cy + 46.0, 8.0, 8.0], [INK, WHITE, if on { GOLD } else { [70.0; 3] }], 128.0);
        }
    }
    // the favorite (else last played) character, live in 3D (`previews.rs` draws `preview_pick(0)` into this box)
    let model = [cx + 10.0, cy + 58.0, 104.0, 150.0];
    d.box3(model, 12.0, [Some(INK), Some(WHITE), Some([80.0, 100.0, 120.0])], 128.0);
    d.q(Tex::Preview(0), super::previews::FIT, [model[0] + 4.0, model[1] + 4.0, model[2] - 8.0, model[3] - 8.0], WHITE, 128.0);
    let (_, fav) = m.card_who();
    d.text(if fav { "Your favorite" } else { "Last played" }, cx + 20.0, cy + 64.0, 9.0, WHITE);
    d.text(hello, cx + 10.0, cy + 212.0, 11.0, [30.0; 3]);
    // what we keep: the Challenge class / cleared / tier, the Gauntlet best
    let mut kept: Vec<(String, String)> = super::challenge_screen::card().into_iter().map(|(a, b)| (a.to_string(), b)).collect();
    let (run, best) = super::gauntlet::card();
    kept.push(("Gauntlet best".into(), best.unwrap_or_else(|| "-".into())));
    if let Some(r) = run {
        kept.push(("Gauntlet run".into(), r));
    }
    let (fx, fw) = (cx + 122.0, cw - 130.0);
    for (j, (a, b)) in kept.iter().take(5).enumerate() {
        let y = cy + 60.0 + 30.0 * j as f32;
        d.text(a, fx, y, 10.0, [40.0; 3]);
        super::home::fit_text(d, b, fx, y + 12.0, 15.0, fw, INK);
    }
    // F23: the original's Data > Stats rows, from the career stats (`player_stats`) of the name shown
    if !full {
        return;
    }
    let rows = hst_play::play::player_stats::career(who).unwrap_or_default().rows();
    let y0 = cy + 228.0;
    d.q(Tex::Solid, [0.0; 4], [cx + 10.0, y0 - 4.0, cw - 20.0, 1.0], [70.0; 3], 128.0);
    let col_w = (cw - 24.0) / 2.0;
    for (j, (s, v)) in rows.iter().enumerate() {
        let (col, line) = (j % 2, j / 2);
        let (x, y) = (cx + 12.0 + col as f32 * col_w, y0 + line as f32 * 20.0);
        d.text(s, x, y, 9.5, [55.0; 3]);
        super::home::fit_text(d, v, x, y + 9.0, 9.0, col_w - 6.0, INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn main_menu() -> Menu {
        let mut m = Menu { screen: Screen::Main, ..Default::default() };
        m.sel = m.main_at(Row::Local);
        m
    }

    #[test]
    fn left_right_cross_the_columns() {
        let mut m = main_menu();
        let rows = m.main_rows();
        let n = shown(&rows).len();
        let lines = n.div_ceil(2);
        let mut out = Vec::new();
        let start = m.sel;
        assert!(m.club_step(Dev::Keys, Press { right: true, ..Default::default() }, &mut out));
        let t = shown(&rows).iter().position(|&(i, _)| i == start).unwrap();
        assert_eq!(m.sel, shown(&rows)[t % lines + lines].0);
        assert!(m.club_step(Dev::Keys, Press { left: true, ..Default::default() }, &mut out));
        assert_eq!(m.sel, start);
    }

    #[test]
    fn a_live_press_waits_for_its_squash() {
        let mut m = main_menu();
        m.club_due(0.0);
        let mut out = Vec::new();
        assert!(m.club_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut out));
        assert_eq!(m.screen, Screen::Main);
        assert_eq!(m.club_due(PRESS / 2.0), None);
        // the hover moving meanwhile doesn't change what opens
        let row = m.sel;
        m.sel = 0;
        let (dev, k) = m.club_due(PRESS).expect("due");
        assert_eq!(m.sel, row);
        let fx = m.step(dev, k);
        assert_eq!(m.screen, Screen::Mode, "{fx:?}");
    }

    /// On every view (wide, 4:3, a phone held up, Menu Size up to 1.5) the tiles, the card, the ticker and Quit stay
    /// in it and clear of each other.
    #[test]
    fn the_layout_fits_every_view() {
        let meets = |[ax, ay, aw, ah]: [f32; 4], [bx, by, bw, bh]: [f32; 4]| ax < bx + bw && bx < ax + aw && ay < by + bh && by < ay + ah;
        for aspect in [16.0 / 9.0, 21.0 / 9.0, 4.0 / 3.0, 19.5 / 9.0, 9.0 / 19.5] {
            for k in [1.0, 1.25, 1.5] {
                let view = super::super::Grid::fit_at(aspect, k).view;
                for n in 1..=9 {
                    let lay = lay(view, n);
                    let [l, t, r, b] = lay.view;
                    let inside = |[x, y, w, h]: [f32; 4]| x >= l && y >= t && x + w <= r && y + h <= b;
                    let quit = [lay.quit[0], lay.quit[1], 120.0, 30.0];
                    let mut parts = vec![quit];
                    parts.extend(lay.ticker.map(|y| [l, y, r - l, 24.0]));
                    parts.extend(lay.card.map(|c| c.0));
                    assert!(parts.iter().all(|&p| inside(p)) && inside(lay.tab), "{aspect} {k} {n}");
                    for &tile in &lay.tiles {
                        assert!(inside(tile) && tile[1] >= t + 58.0, "{aspect} {k} {n}: {tile:?} in {:?}", lay.view);
                        assert!(parts.iter().all(|&p| !meets(tile, p)), "{aspect} {k} {n}: {tile:?} hits {parts:?}");
                    }
                }
            }
        }
        // 4:3 at Menu Size 1: the full card beside two columns, the ticker on
        let lay = lay(super::super::Grid::fit_at(4.0 / 3.0, 1.0).view, 7);
        assert!(lay.card.is_some_and(|c| c.1) && lay.ticker.is_some() && lay.tiles[0][3] == 60.0);
    }
}
