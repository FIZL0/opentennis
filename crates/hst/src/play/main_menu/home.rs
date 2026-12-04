//! B297 (user 2026-10-14, the approved mockups `Main` and `Ultrawide`; ours, menus aren't 1:1): the main menu as a
//! list on the left (a Continue card while there's a saved match or one played this session (B821), Local, Online, Mods, Settings,
//! a smaller Quit at the foot), a preview panel for the highlighted row (a picture, its words and three facts) and a
//! header line with the pads and the disc. No description bar: the legend strip is the footer. A window wide enough
//! (21:9) keeps the list and panel at their 16:9 size and adds a New in the store column (`mods_screen::news`).
//! Laid out in the centred 640×448 space across the whole view (`Grid::extra` past each side), so it scales
//! uniformly at any aspect ratio.

use super::{
    CARD_FILL, COURTS, Dev, Draw, Effect, Press, GOLD, INK, Menu, Screen, Tex, Text, WHITE, Who, legend, mods_screen, options, pointer,
};

/// M196: the host chose Rematch on an online match's result screen and waits in the lobby for every seat to be ready.
static HOST_REMATCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Row {
    /// M195: the newest saved match (`continue_screen`), at the head of the list while there's one.
    Continue,
    Local,
    /// F7: Gauntlet mode (`gauntlet.rs`).
    Gauntlet,
    /// F13: Challenge mode (`challenge_screen.rs`).
    Challenge,
    Online,
    Mods,
    Settings,
    /// M97: Donate (`extras.rs`).
    Extras,
    /// M135: the store has newer versions of installed mods: Update all queues them (`mods_screen::update_all`).
    ModUpdates,
    /// B317: a newer build is out (`update.rs`): Refresh (browser) or Download (desktop).
    Update,
    Quit,
    /// F53: the Clubhouse's Tournament tile (the list's Local holds it).
    Tournament,
    /// F53: the Clubhouse's Daily challenge tile.
    Daily,
    /// F53: the who's-playing switch over the Clubhouse's tiles (Just me / Friends here / Online).
    Switch,
    /// F53: with Online on the switch, the open lobbies, and Join by code.
    FindLobby,
    JoinCode,
}

impl Menu {
    /// The main screen's rows, top to bottom (`sel` indexes them). A web page can't close itself (an `AppExit` there
    /// only freezes it), so the browser build's Quit is Back to launcher (the site page); the phone apps (M106) have
    /// none, the phone closes them.
    pub(super) fn main_rows(&self) -> Vec<Row> {
        // F53: the Clubhouse's own rows (the switch, the mode tiles, the pills)
        if super::clubhouse::on() {
            return super::clubhouse::rows(self);
        }
        let mut v = Vec::new();
        if self.continue_len() > 0 {
            v.push(Row::Continue);
        }
        v.extend([Row::Local, Row::Challenge, Row::Gauntlet, Row::Online, Row::Mods, Row::Settings, Row::Extras]);
        if mods_screen::updating(self).0 > 0 {
            v.push(Row::ModUpdates);
        }
        if crate::update::latest().is_some() {
            v.push(Row::Update);
        }
        if cfg!(not(any(target_os = "ios", target_os = "android"))) {
            v.push(Row::Quit);
        }
        v
    }

    /// Where `r` is on the main screen (Back from its pages lands there).
    pub(super) fn main_at(&self, r: Row) -> usize {
        self.main_rows().iter().position(|x| *x == r).unwrap_or(0)
    }

    /// Back from a match: the main screen on Local, not the Continue card above it (B440, user 2026-10-15).
    pub(super) fn after_match(&mut self) {
        self.saved_stale();
        (self.screen, self.sel) = (Screen::Main, self.main_at(Row::Local));
    }

    /// M196: what the match's result screen chose (`match_stats::next`), done once the menu is back: Rematch launches
    /// the same setup again (the court and umpire it drew too; online, `online_rematch`), New Match opens the select
    /// with everyone's picks kept, to be readied again; Return to the Menu / Back to Lobby are where it came back.
    /// Called every frame: the host's online Rematch waits there for the lobby to be ready.
    pub(super) fn after_result(&mut self, out: &mut Vec<Effect>) {
        use crate::play::match_stats::next::{self, Next};
        use std::sync::atomic::Ordering::Relaxed;
        // M195: the saved matches, read once the menu is up
        self.saved_refresh();
        // F8: back from a cup's match: its Standings, whatever the result screen chose
        if self.tour_frame(out) {
            return;
        }
        // F7: back from a Gauntlet match: its Ladder or the Run over page
        if self.gauntlet_frame(out) {
            return;
        }
        // F13: back from a Challenge match: its result page (or the list, left unfinished)
        if self.challenge_frame(out) {
            return;
        }
        // F41: back from a Daily challenge match: its page, the run moved on or over
        if self.daily_frame(out) {
            return;
        }
        match next::take() {
            Some(Next::Rematch) if self.online() => HOST_REMATCH.store(self.online_rematch(out), Relaxed),
            Some(Next::Rematch) => {
                self.screen = Screen::Playing;
                out.push(Effect::Launch);
            }
            Some(Next::NewMatch) if !self.online() => {
                for p in 0..4 {
                    if !self.bot(p) {
                        self.unready(p);
                    }
                }
                (self.screen, self.sel) = (Screen::Chars, 0);
            }
            _ => {}
        }
        if HOST_REMATCH.load(Relaxed) {
            HOST_REMATCH.store(self.host_rematch(out), Relaxed);
        }
    }
}

/// The panels' sizes (640 units): the list, the gaps, the preview panel's widest, the store column; the content's
/// top and foot (under the title tab, over the legend strip).
pub(super) const LIST_W: f32 = 200.0;
const GAP: f32 = 16.0;
const PANEL_MAX: f32 = 540.0;
const STORE_W: f32 = 170.0;
pub(super) const TOP: f32 = 50.0;
pub(super) const FOOT: f32 = 426.0;
/// Room left of the list for the hand, and right of the last panel.
const LEFT: f32 = 64.0;
const RIGHT: f32 = 16.0;
/// The list's pills.
pub(super) const PILL_H: f32 = 38.0;
pub(super) const PITCH: f32 = 46.0;
/// M195: the Continue card.
const CONTINUE_H: f32 = 70.0;
/// B317's new-version card.
const UPDATE_H: f32 = 48.0;
/// The preview's picture height and the facts' tiles.
pub(super) const PIC_H: f32 = 170.0;
pub(super) const FACT_H: f32 = 44.0;
/// B695: the least a preview's picture comes down to on a short view (`panel_fit`), and the narrowest preview panel
/// beside the list (narrower, the list goes alone, centred: `columns`).
const PIC_MIN: f32 = 90.0;
pub(super) const PANEL_MIN: f32 = 230.0;

/// B695: the content's top and foot on the view `g`: `TOP` and `FOOT` while the 448-unit screen fits it down, closer
/// in by what a big Menu Size cuts off its top and bottom (the title tab and the legend keep to the window's edges).
pub(super) fn span(g: &super::Grid) -> (f32, f32) {
    (TOP + g.view[1].max(0.0), FOOT + (g.view[3] - 432.0).min(0.0))
}

/// B695: a list's rows `hs` tall (each with the gap under it) down from `top`, in `room`: each row's top, `None` for
/// one scrolled out of it. All fit: as they come; else scrolled a whole row at a time to keep row `sel` centred
/// (B840, [`list_shift`]), with a thumb at x `bar` for where the shown part is in the list.
pub(super) fn scrolled(d: &mut Draw, hs: &[f32], sel: usize, top: f32, room: f32, bar: f32) -> Vec<Option<f32>> {
    let total: f32 = hs.iter().sum();
    let starts: Vec<f32> = hs
        .iter()
        .scan(0.0, |y, h| {
            *y += h;
            Some(*y - h)
        })
        .collect();
    if total <= room + 0.5 || hs.is_empty() {
        return starts.iter().map(|s| Some(top + s)).collect();
    }
    let sel = sel.min(hs.len() - 1);
    // B840: the cursor's row centred; a mouse resting in the list keeps it where it was, so a hovered row (which
    // moves the cursor) never scrolls the list under the pointer
    let key = (bar.to_bits(), top.to_bits(), hs.len());
    let band = [bar - 2000.0, top, 2000.0, room];
    let pointing = !super::pointer::MOUSE_IDLE.load(std::sync::atomic::Ordering::Relaxed) && super::pointer::over(band, d.anchor);
    let mut last = SHIFTS.lock().unwrap_or_else(|e| e.into_inner());
    let from = if pointing { last.iter().find(|l| l.0 == key).map(|l| l.1) } else { None };
    let shift = list_shift(hs, sel, room, from);
    last.retain(|l| l.0 != key);
    last.push((key, shift));
    if last.len() > 16 {
        last.remove(0);
    }
    drop(last);
    let track = [bar, top, 5.0, room - 8.0];
    super::roster::rounded(d, track, 2.5, super::look::c(super::look::RULE), 128.0);
    let t = [bar, top + track[3] * shift / total, 5.0, track[3] * room / total];
    super::roster::rounded(d, t, 2.5, super::look::c(super::look::BLUE), 128.0);
    starts.iter().zip(hs).map(|(&s, &h)| (s >= shift - 0.5 && s + h - shift <= room + 0.5).then_some(top + s - shift)).collect()
}

/// B840: where each scrolling list last stood (by its place on the view and its row count), for a mouse resting in it.
static SHIFTS: std::sync::Mutex<Vec<((u32, u32, usize), f32)>> = std::sync::Mutex::new(Vec::new());

/// B840: how far a list of rows `hs` tall that doesn't fit `room` is scrolled, always to a row's top: row `sel`'s
/// middle at the room's middle, held at the first row's top and at the last row's foot (no blank past either end).
/// `from`: where it stood instead, moved only as far as shows row `sel` (a mouse resting in the list).
pub(super) fn list_shift(hs: &[f32], sel: usize, room: f32, from: Option<f32>) -> f32 {
    let starts: Vec<f32> = hs
        .iter()
        .scan(0.0, |y, h| {
            *y += h;
            Some(*y - h)
        })
        .collect();
    let total: f32 = hs.iter().sum();
    let first_at = |y: f32| starts.iter().copied().find(|&s| s >= y - 0.5).unwrap_or(0.0);
    let end = first_at(total - room);
    let (top, foot) = (starts[sel], starts[sel] + hs[sel]);
    let shift = match from {
        Some(was) => was.min(end),
        None => {
            let aim = (top + hs[sel] / 2.0 - room / 2.0).clamp(0.0, (total - room).max(0.0));
            if aim >= total - room - 0.5 {
                end
            } else {
                starts.iter().copied().min_by(|a, b| (a - aim).abs().total_cmp(&(b - aim).abs())).unwrap_or(0.0)
            }
        }
    };
    if top < shift - 0.5 {
        top
    } else if foot - shift > room + 0.5 {
        first_at(foot - room)
    } else {
        shift
    }
}

/// B695: a preview panel `h` tall's parts: its picture's height (`pic` at most), how many of the words' `lines` lines
/// (`lh` apart) show and whether the facts' tiles (if it has any) fit under them. On a short view the picture gives
/// way first (down to `PIC_MIN`), then the facts, then the words' last lines.
pub(super) fn panel_fit(h: f32, lines: usize, lh: f32, facts: bool, pic: f32) -> (f32, usize, bool) {
    let fit = |lines: usize, facts: bool| (h - 16.0 - lines as f32 * lh - if facts { FACT_H + 20.0 } else { 12.0 }).min(pic);
    if fit(lines, facts) >= PIC_MIN {
        return (fit(lines, facts), lines, facts);
    }
    if facts && fit(lines, false) >= PIC_MIN {
        return (fit(lines, false), lines, false);
    }
    let lines = (((h - PIC_MIN - 28.0) / lh).floor().max(0.0) as usize).min(lines);
    (PIC_MIN.min(h - 6.0), lines, false)
}

/// B695: how many lines `para` wraps `s` to in `w` at `size`.
pub(super) fn lines_in(d: &Draw, s: &str, w: f32, size: f32) -> usize {
    let mut n = 0;
    let mut line = String::new();
    for word in s.split_whitespace() {
        if !line.is_empty() && d.width(&format!("{line} {word}"), size) <= w {
            line.push(' ');
            line.push_str(word);
        } else {
            n += 1;
            line = word.into();
        }
    }
    n
}

/// B695: `picture`-style art laid out by `draw` in a design rect `PIC_H`-high (`design` tall) drawn into the picture
/// `pic` (`[x, y, w, h]`), shrunk as one to its height.
pub(super) fn picture_in(d: &mut Draw, pic: [f32; 4], design: f32, draw: impl FnOnce(&mut Draw, [f32; 4])) {
    let s = pic[3] / design;
    let mark = d.mark();
    draw(d, [pic[0], pic[1], pic[2] / s, design]);
    d.scale_since(mark, [pic[0], pic[1]], s);
}

/// Where the panels go on a view `extra` wider than 640 each side: the list's x, the panel's x and width, and the
/// store column's x if it fits.
pub(super) fn columns(extra: f32) -> (f32, f32, f32, Option<f32>) {
    let room = 640.0 + 2.0 * extra - LEFT - RIGHT;
    let rest = room - LIST_W - GAP;
    if rest < PANEL_MIN {
        // B695: too narrow for the panel (a big Menu Size on a 4:3 or tall view): the list alone, centred
        let x = -extra + LEFT + (room - LIST_W) / 2.0;
        return (x, x + LIST_W + GAP, 0.0, None);
    }
    let store = rest - PANEL_MAX >= GAP + STORE_W;
    let panel = rest.min(PANEL_MAX);
    let used = LIST_W + GAP + panel + if store { GAP + STORE_W } else { 0.0 };
    let x = -extra + LEFT + (room - used) / 2.0;
    let px = x + LIST_W + GAP;
    (x, px, panel, store.then_some(px + panel + GAP))
}

/// The tints: the chosen pill, the others, a picture's backdrop by row.
pub(super) const ON: [f32; 3] = [128.0, 108.0, 38.0];
pub(super) const OFF: [f32; 3] = [56.0, 56.0, 67.0];
pub(super) const PAPER: [f32; 3] = [128.0, 128.0, 128.0];
pub(super) const MUTED: [f32; 3] = [45.0, 40.0, 52.0];

fn backdrop(r: Row) -> [f32; 3] {
    match r {
        Row::Continue => [70.0, 92.0, 120.0],
        Row::Local => [100.0, 116.0, 96.0],
        Row::Gauntlet => [122.0, 92.0, 84.0],
        Row::Challenge => [84.0, 100.0, 122.0],
        Row::Online => [92.0, 108.0, 122.0],
        Row::Mods => [114.0, 104.0, 122.0],
        Row::Settings => [118.0, 104.0, 98.0],
        Row::Extras => [118.0, 104.0, 70.0],
        Row::Update => [118.0, 104.0, 70.0],
        Row::ModUpdates => [114.0, 104.0, 122.0],
        Row::Quit => [100.0; 3],
        // F53: the Clubhouse's own rows (the list menu shows none of them)
        Row::Tournament | Row::Daily | Row::Switch | Row::FindLobby | Row::JoinCode => [100.0; 3],
    }
}

/// The build's version line: a release's own tag (B374) or v + the crate version, then the commit (B302).
pub(super) fn version() -> String {
    format!("{} - {}", crate::update::VERSION.unwrap_or(concat!("v", env!("CARGO_PKG_VERSION"))), env!("HST_COMMIT"))
}

/// The main screen.
pub(super) fn layout(d: &mut Draw, m: &Menu, text: &Text, pads: usize, hand_x: f32) {
    // M195: the Continue screen over it
    if m.saved.open {
        return super::continue_screen::layout(d, m, text, hand_x);
    }
    // F22: the Clubhouse (tiles and the player card), the update and stale asks over it as over the list
    if super::clubhouse::on() {
        super::clubhouse::layout(d, m, text, pads);
        stale_layout(d, m, hand_x);
        super::update_ask::layout(d, m, hand_x);
        return;
    }
    d.frame(0, super::WALL);
    // the header's right: pads and disc (the US or, M163a1a, the Japanese release: `exe`), B302's build version and commit
    // under it (`+` if built with local changes; the font has no `·`); `Sides` pins each side of 320 to its own
    // edge, so neither line may reach the middle
    d.anchor = super::Anchor::Sides;
    let head = format!("{pads} pad{}  -  Disc: {}", if pads == 1 { "" } else { "s" }, super::disc_text::serial());
    // B695: shrunk to stay clear of the title tab on a narrow view at a big Menu Size
    let room = 640.0 + 2.0 * m.grid.extra - 16.0 - (super::title_bar::Trap::tab(d.width(super::TITLES[0].0, super::title_bar::SIZE)).sides(18.0).1 + 12.0);
    let size = |d: &Draw, s: &str, size: f32| size * (room / d.width(s, size).max(1.0)).min(1.0);
    let hs = size(d, &head, 16.0);
    let w = d.width(&head, hs);
    d.outlined(|d| d.text(&head, 624.0 - w, 18.0 + (16.0 - hs) / 2.0, hs, WHITE));
    // B374: a release build's own tag
    let version = version();
    let vs = size(d, &version, 10.0);
    let w = d.width(&version, vs);
    d.outlined(|d| d.text(&version, 624.0 - w, 37.0, vs, WHITE));
    d.anchor = super::Anchor::Centre;

    let rows = m.main_rows();
    let sel = m.sel.min(rows.len() - 1);
    let (x, px, pw, store) = columns(m.grid.extra);
    let (top, foot) = span(&m.grid);
    let mut hand = [0.0; 2];
    // B695: a short view (Menu Size past what fills it) closes the pills' gaps up to `MIN_PITCH` (no further than the
    // whole screen does) and then scrolls them over Quit, at its foot, rather than shrink their words
    let whole = pitch(&rows, FOOT - 32.0 - TOP);
    // M195: Continue and both update cards up at once: the pills keep a readable height and the list scrolls
    let whole = if whole.0 < LEAST_PITCH { (LEAST_PITCH, LEAST_PITCH - 4.0) } else { whole };
    let (pitch, ph) = pitch(&rows, foot - 32.0 - top);
    let (pitch, ph) = if pitch < MIN_PITCH.min(whole.0) { (MIN_PITCH.min(whole.0), whole.1.min(MIN_PITCH - 4.0)) } else { (pitch, ph) };
    let hs: Vec<f32> = rows
        .iter()
        .filter(|r| **r != Row::Quit)
        .map(|r| match r {
            Row::Continue => card_h(*r),
            Row::Update | Row::ModUpdates => UPDATE_H + 4.0,
            _ => pitch,
        })
        .collect();
    let at = scrolled(d, &hs, sel, top, foot - 36.0 - top + 4.0, x + LIST_W + 5.0);
    for (i, &r) in rows.iter().enumerate() {
        let on = i == sel;
        let y = match at.get(i) {
            Some(Some(y)) => *y,
            Some(None) => continue,
            None => 0.0,
        };
        let drawn = d.mark();
        let rect = match r {
            Row::Continue => {
                // M195: "Continue" big over its line; B808: the Clubhouse tile's generic line, never which match
                let rect = [x, y, LIST_W, CONTINUE_H];
                d.box3(rect, 12.0, [Some(INK), Some(if on { ON } else { WHITE }), Some(if on { ON } else { CONTINUE_FILL })], 128.0);
                d.text(name(r), x + 14.0, y + 7.0, 26.0, if on { WHITE } else { INK });
                if on {
                    d.text(">", x + LIST_W - 28.0, y + 9.0, 22.0, WHITE);
                }
                super::frame::dotted(d, &super::clubhouse::continue_tagline(m.continue_len()), x + 14.0, y + 37.0, 13.0, LIST_W - 26.0, if on { WHITE } else { INK }, false);
                rect
            }
            Row::Update => {
                // the notice: a gold card under the rows, its button's word big
                let rect = [x, y + 4.0, LIST_W, UPDATE_H];
                d.box3(rect, 12.0, [Some(INK), Some(if on { ON } else { WHITE }), Some(if on { ON } else { [118.0, 100.0, 50.0] })], 128.0);
                d.text("NEW VERSION OUT", x + 14.0, rect[1] + 6.0, 13.0, if on { WHITE } else { [90.0, 60.0, 0.0] });
                d.text(name(r), x + 14.0, rect[1] + 21.0, 22.0, if on { WHITE } else { INK });
                if on {
                    d.text(">", x + LIST_W - 28.0, rect[1] + 21.0, 22.0, WHITE);
                }
                rect
            }
            Row::ModUpdates => {
                // M135: a card like the new version's, its count and Update all big (Updating... once all are queued)
                let rect = [x, y + 4.0, LIST_W, UPDATE_H];
                d.box3(rect, 12.0, [Some(INK), Some(if on { ON } else { WHITE }), Some(if on { ON } else { MODS_UP })], 128.0);
                let (n, going) = mods_screen::updating(m);
                let head = if n == 1 { "1 MOD UPDATE".to_string() } else { format!("{n} MOD UPDATES") };
                d.text(&head, x + 14.0, rect[1] + 6.0, 13.0, if on { WHITE } else { [36.0, 70.0, 48.0] });
                fit_text(d, if going == n { "Updating..." } else { name(r) }, x + 14.0, rect[1] + 21.0, 22.0, LIST_W - 50.0, if on { WHITE } else { INK });
                if on {
                    d.text(">", x + LIST_W - 28.0, rect[1] + 21.0, 22.0, WHITE);
                }
                rect
            }
            Row::Quit => {
                let rect = [x, foot - 32.0, if cfg!(target_arch = "wasm32") { 180.0 } else { 100.0 }, 30.0];
                d.pill_at(rect, [INK, if on { ON } else { [80.0, 70.0, 90.0] }, if on { ON } else { [96.0, 84.0, 108.0] }], if on { 128.0 } else { 100.0 });
                d.text(name(r), x + 18.0, rect[1] + 6.0, 18.0, if on { WHITE } else { INK });
                rect
            }
            _ => {
                let rect = [x, y, LIST_W, ph];
                d.pill_at(rect, [INK, WHITE, if on { ON } else { OFF }], 128.0);
                // B318: squeezed to stay clear of the chosen row's `>` (the words keep their height)
                let (ty, ts) = (y + 7.0 * ph / PILL_H, 24.0 * ph / PILL_H);
                fit_text(d, name(r), x + 20.0, ty, ts, LIST_W - 56.0, if on { INK } else { [100.0; 3] });
                if on {
                    d.text(">", x + LIST_W - 28.0, ty, ts, INK);
                }
                // B205: mods installed or removed since the game started
                if r == Row::Mods && mods_screen::reload_due(m) {
                    d.outlined(|d| d.text("Reload", x + LIST_W - 84.0, y + 10.0, 18.0, GOLD));
                }
                rect
            }
        };
        // the chosen row breathes in and out, as the disc start page's chosen pill (`hst_base::start_page`)
        if on {
            d.scale_since(drawn, [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0], 1.0 + 0.025 * (d.clock * 3.0).sin());
            breathing(drawn.0..d.out.len());
        }
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
        if on {
            hand = [rect[0] - 60.0, rect[1] + rect[3] / 2.0 - 16.0];
        }
    }
    d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [hand[0] + hand_x, hand[1], 64.0, 32.0], WHITE, 128.0);
    if pw > 0.0 {
        preview(d, m, text, rows[sel], pads, [px, top, pw, foot - top]);
    }
    if let Some(sx) = store {
        mods_screen::news(d, m, [sx, top, STORE_W, foot - top]);
    }
    stale_layout(d, m, hand_x);
    super::update_ask::layout(d, m, hand_x);
}

const STALE_TOP: f32 = 226.0;

/// B695: the closest a short view closes the pills up to (their full height, a 4 gap) before the list scrolls instead;
/// with every card up the whole screen closes them up further (`cards_clear_quit`), and a short view no more.
const MIN_PITCH: f32 = PILL_H + 4.0;

/// M195: the Continue card's room in the list (with its gap).
fn card_h(r: Row) -> f32 {
    match r {
        Row::Continue => CONTINUE_H + 10.0,
        _ => 0.0,
    }
}

/// M195: the least the pills close up to before the list scrolls instead (every card up at once).
const LEAST_PITCH: f32 = 32.0;

/// M195: the Continue card's fill, unchosen (the Online row's blue, deeper).
const CONTINUE_FILL: [f32; 3] = [86.0, 104.0, 124.0];

/// The Mod updates card's fill (the Mods row's backdrop, deeper).
const MODS_UP: [f32; 3] = [70.0, 104.0, 80.0];

/// The five pills' pitch and height: M97: with the cards (Continue, Update; M135: Mod updates) they close up so the last
/// card clears Quit, and (all three up) get shorter too.
/// `room` is from the list's top to over Quit.
fn pitch(rows: &[Row], room: f32) -> (f32, f32) {
    let cards: f32 = rows
        .iter()
        .map(|r| match r {
            Row::Continue => card_h(*r),
            Row::Update | Row::ModUpdates => UPDATE_H + 8.0,
            _ => 0.0,
        })
        .sum();
    let pills = rows.iter().filter(|r| !matches!(r, Row::Continue | Row::Update | Row::ModUpdates | Row::Quit)).count().max(1);
    let pitch = PITCH.min(((room - cards) / pills as f32).floor());
    (pitch, PILL_H.min(pitch - 4.0))
}

impl Menu {
    /// One press while the newer-version popup is up (it takes them all): any arrow swaps Update / Play anyway, ✕
    /// picks, ○ closes it on the main menu. Returns whether it was up.
    pub(super) fn stale_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(a) = self.stale.0 else { return false };
        if k.up || k.down || k.left || k.right {
            self.stale.0 = Some(1 - a);
            out.push(Effect::Sound(0));
        } else if k.ok {
            self.stale.0 = None;
            out.push(Effect::Sound(2));
            if a == 0 {
                crate::update::act();
            } else if let Some(r) = self.club.pending.take() {
                // F53: the Clubhouse's online tile it was over
                self.club_open(dev, r, out);
            } else {
                self.go_online(dev, out);
            }
        } else if k.back {
            self.stale.0 = None;
            self.club.pending = None;
            out.push(Effect::Sound(1));
        }
        true
    }

    /// The list menu's Online, as `dev`: its page of the Clubhouse's online tiles as rows (F57: Quick play, host,
    /// team up, Find a lobby, Join by code), ○ back on Online.
    pub(super) fn go_online(&mut self, dev: Dev, out: &mut Vec<Effect>) {
        self.online_prep(dev, out);
        // B908: a lobby kept open: that lobby again (B915a: opened again here, it comes back here: Keep open home on
        // Online, Leave this page, on the row that first opened it, else the first)
        if self.reopen_kept(out) {
            self.net.hosts.get_or_insert(0);
        } else {
            self.hosts_open(out);
        }
    }

    /// Online's players set (`go_online`), the network loaded, the screen left as it is (F53: the Clubhouse's online
    /// tiles go on to their own page).
    pub(super) fn online_prep(&mut self, dev: Dev, out: &mut Vec<Effect>) {
        self.rematch = false;
        // concept: whoever picks Online is 1P there (the keyboard too, over a pad's 1P)
        (self.seats, self.p1) = ([Some(dev), None, None, None], Some(dev));
        self.net.status.clear();
        // M199: no saved match waits for a lobby (Continue's Open lobby sets it after this)
        self.net.host_save = false;
        // F57: not opened from the list menu's Online page (`go_online` opens it after this)
        self.net.hosts = None;
        out.push(Effect::Online(super::online::Fx::Load));
    }
}

/// The newer-version popup over a dimmed main menu, in the Mods-changed popup's style (`mods_screen::ask_layout`).
fn stale_layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    let Some(a) = m.stale.0 else { return };
    use super::super::menu::{CHOSEN, PANEL, UNCHOSEN};
    if let Some(i) = d.out.iter().rposition(|q| q.tex == Tex::Cursor) {
        d.out.remove(i);
    }
    // a tap off the popup is ○
    d.popup(Some(pointer::Act::Row(0, Press { ok: false, back: true, ..pointer::OK })));
    d.anchor = super::Anchor::Span;
    d.q(Tex::Solid, [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 80.0);
    d.anchor = super::Anchor::Centre;
    d.box3([160.0, STALE_TOP - 70.0, 320.0, 70.0 + 72.0 + 16.0], 16.0, [Some(INK), Some(WHITE), Some(PANEL)], 128.0);
    d.outlined(|d| d.label("A new version is out.", 320.0, STALE_TOP - 56.0, 22.0, 288.0, WHITE));
    d.outlined(|d| d.label("Online play works best on it.", 320.0, STALE_TOP - 32.0, 18.0, 288.0, WHITE));
    for (k, word) in [crate::update::button(), "Play anyway"].into_iter().enumerate() {
        let y = STALE_TOP + 40.0 * k as f32;
        let on = k == a;
        d.pill_at([176.0, y, 288.0, 32.0], [INK, WHITE, if on { CHOSEN } else { UNCHOSEN }], 128.0);
        d.hit([176.0, y, 288.0, 32.0], pointer::Act::Row(k, pointer::OK));
        d.label(word, 320.0, y + 6.0, 20.0, 160.0, if on { WHITE } else { UNCHOSEN.map(|c| c * 1.4) });
    }
    d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [116.0 + hand_x, STALE_TOP + 40.0 * a as f32, 64.0, 32.0], WHITE, 128.0);
    d.said = "A new version is out. Online play works best on it.".into();
}

fn name(r: Row) -> &'static str {
    match r {
        Row::Continue => "Continue",
        Row::Local => "Local",
        Row::Gauntlet => "Gauntlet",
        Row::Challenge => "Challenge",
        Row::Online => "Online",
        Row::Mods => "Mods",
        Row::Settings => "Settings",
        Row::Extras => "Donate",
        Row::Update => crate::update::button(),
        Row::ModUpdates => "Update all",
        Row::Quit if cfg!(target_arch = "wasm32") => "Back to launcher",
        Row::Quit => "Quit",
        Row::Tournament | Row::Daily | Row::Switch | Row::FindLobby | Row::JoinCode => "",
    }
}

/// `s` from (x, y) at `size` in `max` px: too long, it slides along to its end and back, clipped (never squeezed).
pub(super) fn fit_text(d: &mut Draw, s: &str, x: f32, y: f32, size: f32, max: f32, rgb: [f32; 3]) {
    let t = d.clock;
    super::mods_screen::grid::marquee(d, s, [x, y], size, max, rgb, Some(t));
}

/// `s` word-wrapped to `w` at `size` from (x, y), at most `lines` lines ("..." if that cuts it); the y under it.
pub(super) fn para(d: &mut Draw, s: &str, x: f32, y: f32, w: f32, size: f32, lines: usize, rgb: [f32; 3]) -> f32 {
    let mut out: Vec<String> = Vec::new();
    for word in s.split_whitespace() {
        match out.last_mut() {
            Some(l) if d.width(&format!("{l} {word}"), size) <= w => {
                l.push(' ');
                l.push_str(word);
            }
            _ => out.push(word.into()),
        }
    }
    // B695: words cut short (a short view at a big Menu Size) end in "..." on the last line shown
    if lines > 0 && out.len() > lines {
        let last = &mut out[lines - 1];
        while d.width(&format!("{last}..."), size) > w && last.contains(' ') {
            last.truncate(last.rfind(' ').unwrap_or(0));
        }
        last.push_str("...");
    }
    let mut y = y;
    for l in out.iter().take(lines) {
        fit_text(d, l, x, y, size, w, rgb);
        y += size * 1.35;
    }
    y
}

/// The highlighted row's panel in `[x, y, w, h]`: its picture with its name over the foot, its words, three facts.
fn preview(d: &mut Draw, m: &Menu, text: &Text, r: Row, pads: usize, [x, y, w, h]: [f32; 4]) {
    d.box3([x, y, w, h], 16.0, [Some(INK), Some(WHITE), Some(PAPER)], 118.0);
    let save = m.newest_save().map(|c| &c.head);
    let words = match r {
        // B808: generic, as the Clubhouse tile: never the saved match's players or score (B803: a saved cup counts)
        Row::Continue if m.saved.list.is_empty() && m.saved.cup.is_some() && !m.rematch => {
            "Picks up the tournament where you left it: same names, draw and results.".into()
        }
        // B821: the last match played is Continue's first card
        Row::Continue if m.continue_len() == 1 && m.rematch => {
            "Play the last match again: same players, characters, costumes, court, umpire and length. A random court or umpire is drawn again.".into()
        }
        Row::Continue if m.rematch => format!("Play the last match again, or pick up a saved one. {} to choose from: Continue lists them all.", m.continue_len()),
        Row::Continue => continue_words(m.continue_len()),
        Row::Local => format!("{} Or run a tournament: a knockout cup for 2-16 named players, played match by match.", text.msg(188).trim_end()),
        Row::Challenge => "Climb the classes match by match against set opponents and rules, and unlock characters, costumes, courts and umpires. Lost matches get easier.".into(),
        Row::Gauntlet => "Computer players one after another, a rank harder each win: pick where you start on the ladder and see how far you climb. One loss ends the run.".into(),
        Row::Online => "Play over the internet or on this network: quick play, host a lobby, team up with friends, find a lobby or join one by code.".into(),
        Row::Mods => "Get characters, courts and umpires from the mod store, and manage the ones you have.".into(),
        Row::Settings => text.msg(190).to_string(),
        Row::Extras => "Donate: what building OpenTennis has taken so far, and a link to support my work on Ko-fi.".into(),
        Row::Update if cfg!(target_arch = "wasm32") => "A new version is out. Refresh loads this page again with it; your settings and mods stay.".into(),
        Row::Update if crate::update::installs() && cfg!(target_os = "android") => "A new version is out. Update downloads it, checks its signature and asks Android to install it over this app; your disc, settings and mods stay.".into(),
        Row::Update if crate::update::installs() => "A new version is out. Update downloads it, checks its signature and restarts the game into it; your settings and mods stay.".into(),
        Row::Update if crate::update::through().is_some() => format!("A new version is out. Update opens {}, which installed this app, to install it over this one; your disc, settings and mods stay.", crate::update::through().unwrap_or_default()),
        Row::Update if cfg!(target_os = "ios") => "A new version is out. Download opens its release page: install its .ipa over this app the way you installed this one (AltStore, Sideloadly...); your disc, settings and mods stay.".into(),
        Row::Update if cfg!(target_os = "android") => "A new version is out. Download opens its release page: install its .apk over this app; your disc, settings and mods stay.".into(),
        Row::Update => "A new version is out. Download opens its release page: replace this game with the new build and keep your settings and mods folders next to it.".into(),
        Row::Quit if cfg!(target_arch = "wasm32") => "Leave the game for the launcher page: your disc, settings, mods and files. Play there comes back here.".into(),
        Row::Quit => "Close the game.".into(),
        Row::ModUpdates => "The mod store has newer versions of mods you installed. Update all downloads and installs every one; Reload afterwards to play them.".into(),
        Row::Tournament | Row::Daily | Row::Switch | Row::FindLobby | Row::JoinCode => String::new(),
    };
    let on = |b: bool| if b { "On" } else { "Off" }.to_string();
    let facts: Vec<(&str, String)> = match r {
        Row::Continue => match save {
            Some(h) => vec![("Mode", super::continue_screen::mode_words(h)), ("Court", m.court_short(text, m.save_court(h))), ("Saved", super::continue_screen::ago(h.saved, super::continue_screen::now()))],
            None => match &m.saved.cup {
                Some(c) => vec![("Mode", "Tournament".into()), ("Next", super::continue_cup::round(c)), ("Still in", super::continue_cup::still_in(c))],
                None => vec![],
            },
        },
        Row::Local => {
            // F8 (mockup v4): the third card beside Singles and Doubles
            let cup = if super::tour::resume_line().is_some() { "Cup saved" } else { "2-16 names" }.to_string();
            let mut v = vec![("Singles", "1-2 players".to_string()), ("Doubles", "1-4 players".into()), ("Tournament", cup)];
            if m.rematch {
                let court = m.court_short(text, m.court);
                v.push(("Last match", format!("{}, {court}", if m.doubles { "Doubles" } else { "Singles" })));
            }
            v
        }
        Row::Challenge => super::challenge_screen::card(),
        Row::Gauntlet => {
            let (run, best) = super::gauntlet::card();
            let mut v = vec![("Best run", best.unwrap_or_else(|| "None yet".into()))];
            v.extend(run.map(|r| ("Run saved", r)));
            v
        }
        Row::Online => vec![("Play", "Quick, host or join".into()), ("Players", "Up to 4".into())],
        Row::Mods => {
            let mut v = vec![("Installed", format!("{} character{}", m.mods.len(), if m.mods.len() == 1 { "" } else { "s" }))];
            if let Some(u) = mods_screen::updates(m) {
                v.push(("Updates", format!("{} ready", u.len())));
            }
            if let Some(n) = mods_screen::fresh_len(m) {
                v.push(("Store", format!("{n} not installed")));
            }
            v
        }
        Row::ModUpdates => {
            let (n, going) = mods_screen::updating(m);
            let mut v = vec![("Updates", format!("{n} ready")), ("At once", m.settings.downloads_at_once().to_string())];
            if going > 0 {
                v.push(("Under way", going.to_string()));
            }
            v
        }
        Row::Update if cfg!(target_arch = "wasm32") => vec![("Refresh", "Reloads this page".into()), ("Keeps", "Settings, mods, ISO".into())],
        Row::Update if crate::update::installs() && cfg!(target_os = "android") => vec![("Update", "Download, check, install".into()), ("Keeps", "Settings, mods, ISO".into())],
        Row::Update if crate::update::installs() => vec![("Update", "Download, check, restart".into()), ("Keeps", "Settings, mods, ISO".into())],
        Row::Update if crate::update::through().is_some() => vec![("Update", format!("Opens {}", crate::update::through().unwrap_or_default())), ("Keeps", "Settings, mods, ISO".into())],
        Row::Update if cfg!(target_os = "ios") => vec![("Download", "GitHub release page".into()), ("Install", ".ipa over this app".into())],
        Row::Update if cfg!(target_os = "android") => vec![("Download", "GitHub release page".into()), ("Install", ".apk over this app".into())],
        Row::Update => vec![("Download", "GitHub release page".into()), ("Builds", "Linux, Windows".into())],
        Row::Settings => vec![("Pages", options::tabs_shown().len().to_string()), ("Texture replacements", on(m.settings.upscaled_textures)), ("Menu music", on(m.settings.menu_music))],
        Row::Extras => match super::extras::stats() {
            Some(s) => vec![("Prompts", super::extras::short(s.prompts)), ("Tokens", super::extras::short(s.tokens)), ("Commits", super::extras::short(s.commits))],
            None => vec![("Donate", "ko-fi.com/fizlo".into())],
        },
        Row::Quit | Row::Tournament | Row::Daily | Row::Switch | Row::FindLobby | Row::JoinCode => vec![],
    };
    // B695: on a short view the picture gives way, then the facts, then the words' last lines
    let lines = lines_in(d, &words, w - 36.0, 17.0).min(4);
    let (pic_h, lines, facts_shown) = if r == Row::Quit { (44.0, lines, false) } else { panel_fit(h, lines, 17.0 * 1.35, !facts.is_empty(), PIC_H) };
    let pic = [x + 3.0, y + 3.0, w - 6.0, pic_h];
    if r != Row::Quit {
        d.box3(pic, 13.0, [None, None, Some(backdrop(r))], 128.0);
        d.q(Tex::Solid, [0.0; 4], [x, y + 3.0 + pic_h, w, 2.5], INK, 128.0);
        picture_in(d, pic, PIC_H, |d, pic| picture(d, m, r, pads, pic));
        d.outlined(|d| d.text(name(r), x + 18.0, y + pic_h - 34.0, 34.0, WHITE));
    } else {
        d.outlined(|d| d.text(name(r), x + 18.0, y + 14.0, 34.0, WHITE));
    }
    para(d, &words, x + 18.0, y + pic_h + 16.0, w - 36.0, 17.0, lines, INK);
    let facts = if facts_shown { facts } else { vec![] };
    let n = facts.len().max(1) as f32;
    let tw = (w - 36.0 - 10.0 * (n - 1.0)) / n;
    for (i, (k, v)) in facts.iter().enumerate() {
        let tx = x + 18.0 + (tw + 10.0) * i as f32;
        let ty = y + h - 16.0 - FACT_H;
        d.box3([tx, ty, tw, FACT_H], 10.0, [Some(INK), Some(PAPER), Some(PAPER)], 128.0);
        fit_text(d, &k.to_uppercase(), tx + 10.0, ty + 6.0, 12.0, tw - 20.0, MUTED);
        fit_text(d, v, tx + 10.0, ty + 21.0, 17.0, tw - 20.0, INK);
    }
}

/// The picture: a tile per input device (a seat each), the courts, the installed mods'
/// portraits, or the Settings pages.
fn picture(d: &mut Draw, m: &Menu, r: Row, pads: usize, [x, y, w, h]: [f32; 4]) {
    match r {
        Row::Continue => {
            if let Some(c) = m.newest_save() {
                save_picture(d, m, c, [x, y, w, h]);
            }
        }
        Row::Local => {
            // the devices plugged in now, each a seat (the keyboard first, then the pads), and the next seat free
            let mut seats: Vec<(&str, String)> = vec![if super::touch_page() { ("phone", "Touch".into()) } else { ("keys", "Keyboard".into()) }];
            seats.extend((1..=pads).map(|k| ("pad", format!("Pad {k}"))));
            seats.truncate(4);
            device_tiles(d, &seats, [x, y, w, h]);
            caption(d, "Connected controllers: each one takes a seat", x + w - 13.0, y + h - 21.0, [23.0, 45.0, 22.0]);
        }
        Row::Gauntlet => super::gauntlet::picture(d, [x, y, w, h]),
        Row::Challenge => super::challenge_screen::picture(d, [x, y, w, h]),
        Row::Online => {
            // the courts' tiles (`Confirmation_02`: courts 0–6 down its left column, 7–10 its right)
            let (tw, th) = (92.0 * 0.9, 68.0 * 0.9);
            let cols = ((w - 20.0) / (tw + 8.0)) as usize;
            for k in 0..(cols * 2).min(COURTS) {
                let tile = if k < 7 { 2 * k } else { 2 * (k - 7) + 1 };
                let (col, row) = (k % cols, k / cols);
                let x0 = x + (w - cols as f32 * (tw + 8.0) + 8.0) / 2.0;
                let dst = [x0 + (tw + 8.0) * col as f32, y + 14.0 + (th + 8.0) * row as f32, tw, th];
                d.q(super::C02, [96.0 * (tile % 2) as f32, 72.0 * (tile / 2) as f32, 92.0, 68.0], dst, WHITE, 128.0);
            }
        }
        Row::Mods | Row::ModUpdates => {
            mod_tiles(d, m, [x, y, w, h]);
            if !m.mods.is_empty() {
                caption(d, "Newest installed first", x + w - 13.0, y + h - 21.0, [45.0, 30.0, 51.0]);
            }
        }
        Row::Settings => {
            // B632: as many across as the pills need to stay clear of the row's name over the picture's foot (a narrow
            // panel, 4:3 or portrait, shrinks them rather than stacking them over the name and words)
            let pages = options::tabs_shown();
            let (cols, pw) = settings_pills(pages.len(), w, h);
            let x0 = x + (w - cols as f32 * (pw + 10.0) + 10.0) / 2.0;
            for (k, (page, _)) in pages.iter().enumerate() {
                let dst = [x0 + (pw + 10.0) * (k % cols) as f32, y + 14.0 + 40.0 * (k / cols) as f32, pw, 32.0];
                d.pill_at(dst, [INK, WHITE, OFF], 128.0);
                d.label(page, dst[0] + pw / 2.0, dst[1] + 6.0, 20.0, pw - 24.0, [110.0; 3]);
            }
        }
        Row::Update => {
            // this build's and the new one's, side by side
            let (old, new) = (crate::update::ours(), crate::update::latest().unwrap_or_default());
            let tw = ((w - 80.0) / 2.0).min(150.0);
            let x0 = x + (w - 2.0 * tw - 40.0) / 2.0;
            for (k, (label, v, fill)) in [("NOW", old, OFF), ("NEW", new, ON)].into_iter().enumerate() {
                let r = [x0 + (tw + 40.0) * k as f32, y + 34.0, tw, 64.0];
                d.box3(r, 10.0, [Some(INK), Some(WHITE), Some(fill)], 128.0);
                d.centred(label, r[0] + tw / 2.0, r[1] + 8.0, 13.0, WHITE);
                d.label(&v, r[0] + tw / 2.0, r[1] + 26.0, 24.0, tw - 16.0, WHITE);
            }
            d.outlined(|d| d.centred(">", x0 + tw + 20.0, y + 52.0, 28.0, WHITE));
            // B374: the install's progress bar and words
            if let Some((says, k)) = crate::update::progress() {
                let bw = 2.0 * tw + 40.0;
                if let Some(k) = k {
                    let r = [x0, y + 108.0, bw, 14.0];
                    d.box3(r, 7.0, [Some(INK), Some(WHITE), Some(OFF)], 128.0);
                    d.box3([r[0], r[1], (bw * k).max(14.0), 14.0], 7.0, [None, None, Some(ON)], 128.0);
                }
                d.outlined(|d| d.label(&says, x0 + bw / 2.0, y + 126.0, 12.0, bw, WHITE));
            }
        }
        Row::Extras => {
            d.outlined(|d| d.centred("Ko-fi", x + w / 2.0, y + 40.0, 48.0, WHITE));
            d.centred("ko-fi.com/fizlo", x + w / 2.0, y + 96.0, 20.0, WHITE);
        }
        Row::Quit | Row::Tournament | Row::Daily | Row::Switch | Row::FindLobby | Row::JoinCode => {}
    }
}

/// M195: the Continue picture; B808: generic, the saved count big over the newest save's chip (never its players or score).
fn save_picture(d: &mut Draw, m: &Menu, c: &super::continue_screen::Card, [x, y, w, _]: [f32; 4]) {
    let n = m.saved.list.len();
    d.centred(&n.to_string(), x + w / 2.0, y + 40.0, 54.0, INK);
    d.centred(if n == 1 { "saved match" } else { "saved matches" }, x + w / 2.0, y + 98.0, 14.0, MUTED);
    let (words, fill) = match &c.refusal {
        Some(r) => (r.clone(), [46.0, 50.0, 58.0]),
        None => ("Ready".to_string(), [23.0, 84.0, 48.0]),
    };
    let cw = d.width(&words, 12.0) + 20.0;
    d.box3([x + (w - cw) / 2.0, y + 14.0, cw, 18.0], 8.0, [Some(INK), None, Some(fill)], 128.0);
    d.label(&words, x + w / 2.0, y + 16.5, 12.0, cw - 8.0, WHITE);
}

/// The Settings picture's page pills for `n` pages in a picture `w` × `h`: how many across and how wide (150 at
/// most, 3 across at most while that holds them), with the rows (40 apart from 14 down) ending clear of the row's
/// name, which sits over the picture's last 37.
fn settings_pills(n: usize, w: f32, h: f32) -> (usize, f32) {
    let rows = (((h - 37.0 - 4.0 - 14.0 - 32.0) / 40.0).max(0.0) as usize + 1).max(1);
    let cols = (((w - 20.0) / 160.0) as usize).clamp(1, 3).max(n.div_ceil(rows));
    (cols, ((w - 20.0) / cols as f32 - 10.0).min(150.0))
}

/// B808: the Continue panel's words for `n` saved matches: what Continue does, never which match.
fn continue_words(n: usize) -> String {
    let which = if n > 1 { format!(" {n} games are saved: Continue lists them all.") } else { String::new() };
    format!("Pick up a saved match where you left it, as it stood: same players, court and umpire.{which}")
}

/// `s` at 8.5 units ending at `right`.
fn caption(d: &mut Draw, s: &str, right: f32, y: f32, rgb: [f32; 3]) {
    let w = d.width(s, 8.5);
    d.text(s, right - w, y, 8.5, rgb);
}

/// The seats' tiles across the top of picture `[x, y, w, _]`: one per device (`seats`: its glyph and name) in the
/// players' colours, then a dashed one for the next seat (Press to join) while there's room.
fn device_tiles(d: &mut Draw, seats: &[(&str, String)], [x, y, w, _]: [f32; 4]) {
    let (pad, gap, th) = (14.0, 7.0, 98.0);
    let tw = (w - 2.0 * pad - 3.0 * gap) / 4.0;
    let n = (seats.len() + 1).min(4);
    let x0 = x + (w - n as f32 * tw - (n - 1) as f32 * gap) / 2.0;
    for (k, &fill) in CARD_FILL.iter().enumerate().take(n) {
        let r = [x0 + (tw + gap) * k as f32, y + 14.0, tw, th];
        let cx = r[0] + tw / 2.0;
        let p = format!("{}P", k + 1);
        match seats.get(k) {
            Some((glyph, name)) => {
                d.box3(r, 8.0, [Some(INK), Some([96.0; 3]), Some(fill)], 128.0);
                d.centred(&p, cx, r[1] + 14.0, 16.0, WHITE);
                device_glyph(d, glyph, cx, r[1] + 51.0, fill);
                d.label(name, cx, r[1] + 70.0, 10.0, tw - 12.0, WHITE);
            }
            None => {
                d.box3(r, 8.0, [None, None, Some([40.0, 36.0, 44.0])], 40.0);
                dashed(d, r, 8.0, [72.0, 66.0, 78.0]);
                d.centred(&p, cx, r[1] + 22.0, 16.0, WHITE);
                // B362: "Press ✕" in the pads' button art; B434: Enter still joins but isn't shown (the keyboard is 1P's
                // if anyone's)
                press_hint(d, "", cx, r[1] + 49.0, 8.5, tw - 8.0, WHITE);
                d.centred("to join", cx, r[1] + 62.0, 8.5, WHITE);
            }
        }
    }
}

/// B362: "Press" and each connected pad's ✕, a slash between, in the legend's button art (`legend::join_styles`, as
/// the Button Icons setting has them), then `tail`: centred on `cx`, the words `size` high from `y`, the buttons a
/// little taller around their middle, all shrunk as one to fit `max` wide. B434: never the keyboard's Enter (it still
/// joins; the keyboard is 1P's if anyone's).
pub(super) fn press_hint(d: &mut Draw, tail: &str, cx: f32, y: f32, size: f32, max: f32, rgb: [f32; 3]) {
    let styles = legend::join_styles();
    if styles.is_empty() {
        d.label(&format!("Connect a controller{tail}"), cx, y, size, max, rgb);
        return;
    }
    let ih = size * 1.6;
    let (head, slash) = (d.width("Press ", size), d.width(" / ", size));
    let icons: f32 = styles.iter().map(|&s| legend::ok_aspect(s) * ih).sum::<f32>() + slash * (styles.len() - 1) as f32;
    let full = head + icons + d.width(tail, size);
    let k = (max / full.max(1.0)).min(1.0);
    let y = y + size * (1.0 - k) / 2.0;
    let (size, ih) = (size * k, ih * k);
    let mut x = cx - full * k / 2.0;
    d.text("Press ", x, y, size, rgb);
    x += head * k;
    for (n, &s) in styles.iter().enumerate() {
        if n > 0 {
            d.text(" / ", x, y, size, rgb);
            x += slash * k;
        }
        let iw = legend::ok_aspect(s) * ih;
        d.q(Tex::Button(s), [0.0; 4], [x, y + size / 2.0 - ih / 2.0, iw, ih], WHITE, 128.0);
        x += iw;
    }
    d.text(tail, x, y, size, rgb);
}

/// A device's line drawing centred on (cx, cy) in white over the tile's fill `bg`: a keyboard, a pad or a phone.
fn device_glyph(d: &mut Draw, glyph: &str, cx: f32, cy: f32, bg: [f32; 3]) {
    let solid = |d: &mut Draw, r: [f32; 4]| d.q(Tex::Solid, [0.0; 4], r, WHITE, 128.0);
    match glyph {
        "keys" => {
            d.box3([cx - 15.0, cy - 7.0, 30.0, 14.0], 3.0, [Some(WHITE), None, None], 128.0);
            d.box3([cx - 13.5, cy - 5.5, 27.0, 11.0], 2.0, [Some(bg), None, None], 128.0);
            for k in 0..6 {
                solid(d, [cx - 11.0 + 4.0 * k as f32, cy - 3.5, 2.0, 2.0]);
            }
            solid(d, [cx - 8.0, cy + 1.0, 16.0, 1.5]);
        }
        "pad" => {
            d.pill_at([cx - 16.0, cy - 8.0, 32.0, 16.0], [WHITE, WHITE, bg], 128.0);
            solid(d, [cx - 9.5, cy - 4.0, 1.6, 8.0]);
            solid(d, [cx - 12.5, cy - 0.8, 7.6, 1.6]);
            for (dx, dy) in [(6.5, -2.0), (9.5, 1.0)] {
                d.pill_at([cx + dx - 1.4, cy + dy - 1.4, 2.8, 2.8], [WHITE, WHITE, WHITE], 128.0);
            }
        }
        _ => {
            d.box3([cx - 7.0, cy - 11.0, 14.0, 22.0], 3.0, [Some(WHITE), None, None], 128.0);
            d.box3([cx - 5.5, cy - 9.5, 11.0, 19.0], 2.0, [Some(bg), None, None], 128.0);
            solid(d, [cx - 2.0, cy + 6.5, 4.0, 1.2]);
        }
    }
}

/// A dashed outline round `[x, y, w, h]` (its straight runs, clear of the `c`-unit corners).
fn dashed(d: &mut Draw, [x, y, w, h]: [f32; 4], c: f32, rgb: [f32; 3]) {
    let (dash, t) = (5.0, 1.5);
    let run = |d: &mut Draw, len: f32, at: &dyn Fn(f32) -> [f32; 4]| {
        let n = ((len - 2.0 * c) / (2.0 * dash)).floor().max(1.0);
        let step = (len - 2.0 * c) / n;
        for k in 0..n as usize {
            d.q(Tex::Solid, [0.0; 4], at(c + step * k as f32 + (step - dash) / 2.0), rgb, 128.0);
        }
    };
    run(d, w, &|s| [x + s, y, dash, t]);
    run(d, w, &|s| [x + s, y + h - t, dash, t]);
    run(d, h, &|s| [x, y + s, t, dash]);
    run(d, h, &|s| [x + w - t, y + s, t, dash]);
}

/// The Mods picture's grid: 7 across, 2 down.
const MOD_COLS: usize = 7;
const MOD_TILES: usize = 2 * MOD_COLS;

/// The installed mods the Mods picture shows, newest first: every one if they fit, else one tile short (the last
/// tile is "+N", the rest).
fn shown_mods(m: &Menu) -> Vec<usize> {
    let order: Vec<usize> = if m.newest.len() == m.mods.len() { m.newest.clone() } else { (0..m.mods.len()).collect() };
    let n = if order.len() > MOD_TILES { MOD_TILES - 1 } else { order.len() };
    order.into_iter().take(n).collect()
}

/// The gold behind a mod's portrait (and its initial before the face is baked), and the initial's.
const TILE_GOLD: [f32; 3] = [104.0, 88.0, 43.0];
const TILE_LETTER: [f32; 3] = [69.0, 53.0, 25.0];

/// The Mods picture's portrait tiles in `[x, y, w, _]`: each mod's face cropped square on gold (its initial until
/// the face is baked), its name along the foot, UPDATE if the store has a newer one; "+N" for the rest.
fn mod_tiles(d: &mut Draw, m: &Menu, [x, y, w, _]: [f32; 4]) {
    if m.mods.is_empty() {
        // B632: wrapped inside a narrow (4:3, portrait) picture
        para(d, "No mods installed yet: browse the store or add one.", x + 18.0, y + 20.0, w - 36.0, 14.0, 3, INK);
        return;
    }
    let (pad, gap) = (12.0, 4.0);
    let ts = ((w - 2.0 * pad - (MOD_COLS - 1) as f32 * gap) / MOD_COLS as f32).min(50.0);
    let x0 = x + (w - MOD_COLS as f32 * ts - (MOD_COLS - 1) as f32 * gap) / 2.0;
    let ups = mods_screen::updates(m).unwrap_or_default();
    let shown = shown_mods(m);
    let rest = m.mods.len() - shown.len();
    for k in 0..shown.len() + usize::from(rest > 0) {
        let r = [x0 + (ts + gap) * (k % MOD_COLS) as f32, y + 11.0 + (ts + gap) * (k / MOD_COLS) as f32, ts, ts];
        let Some(&i) = shown.get(k) else {
            d.box3(r, 5.0, [Some(INK), None, Some([62.0, 60.0, 75.0])], 128.0);
            d.label(&format!("+{rest}"), r[0] + ts / 2.0, r[1] + ts / 2.0 - 9.0, 18.0, ts - 8.0, WHITE);
            continue;
        };
        let md = &m.mods[i];
        d.box3(r, 5.0, [Some(INK), None, Some(TILE_GOLD)], 128.0);
        let initial = md.name.chars().take(1).collect::<String>().to_uppercase();
        d.centred(&initial, r[0] + ts / 2.0, r[1] + ts * 0.12, ts * 0.56, TILE_LETTER);
        // once baked: the gold again over the initial, then the face's middle (its round icon's corners are clear)
        let inner = [r[0] + 1.5, r[1] + 1.5, ts - 3.0, ts - 3.0];
        let who = Who::Mod(i);
        d.q(Tex::Cover(who), [0.0; 4], [inner[0] + 3.0, inner[1] + 3.0, inner[2] - 6.0, inner[3] - 6.0], TILE_GOLD, 128.0);
        d.q(Tex::Face(who), [8.0, 6.0, 48.0, 48.0], inner, WHITE, 128.0);
        let sh = (ts * 0.2).max(8.0);
        d.box3([inner[0], inner[1] + inner[3] - sh, inner[2], sh], 2.5, [None, None, Some([21.0, 18.0, 24.0])], 92.0);
        d.label(&md.name, r[0] + ts / 2.0, inner[1] + inner[3] - sh + sh * 0.12, sh * 0.85, ts - 6.0, WHITE);
        if ups.contains(&md.dir.as_path()) {
            let bw = 26.0;
            d.box3([r[0] + ts - bw - 2.5, r[1] + 2.5, bw, 8.0], 3.0, [None, None, Some([23.0, 72.0, 45.0])], 128.0);
            d.label("UPDATE", r[0] + ts - bw / 2.0 - 2.5, r[1] + 3.0, 7.0, bw - 4.0, WHITE);
        }
    }
}

/// Every face the main screen's pictures can show (the newest save's players, the Mods row's tiles), in the order they
/// draw: what `previews.rs` bakes and reads first while this screen is up, so they fill in on their own.
pub(super) fn faces(m: &Menu) -> Vec<Who> {
    let mut v: Vec<Who> = m.save_faces();
    v.extend(shown_mods(m).into_iter().map(Who::Mod));
    // F22: the Clubhouse's mascots and player card
    v.extend(super::clubhouse::faces(m));
    let mut seen = std::collections::HashSet::new();
    v.retain(|w| seen.insert(*w));
    v
}

/// P137: the breathing row's quads this frame (`hst_base::calm`: the menus count as still while only it moves),
/// packed start << 32 | end; taken each frame by [`breath_marks`].
static BREATH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub(super) fn breathing(r: std::ops::Range<usize>) {
    BREATH.store((r.start as u64) << 32 | r.end as u64, std::sync::atomic::Ordering::Relaxed);
}

/// P137: marks the quads the breathing row drew this frame [`hst_base::calm::Ambient`] (after `draw`).
pub(super) fn breath_marks(mut commands: bevy::prelude::Commands, slots: bevy::prelude::Query<(bevy::prelude::Entity, &super::Slot, bevy::prelude::Has<hst_base::calm::Ambient>)>) {
    let b = BREATH.swap(0, std::sync::atomic::Ordering::Relaxed);
    let r = (b >> 32) as usize..(b & 0xffff_ffff) as usize;
    for (e, super::Slot(i), has) in &slots {
        match (r.contains(i), has) {
            (true, false) => _ = commands.entity(e).insert(hst_base::calm::Ambient),
            (false, true) => _ = commands.entity(e).remove::<hst_base::calm::Ambient>(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The list and panel keep their size from 16:9 to 21:9 and the store column only comes in when it fits; a 4:3
    /// view still has them all on screen, the hand included.
    #[test]
    fn columns_fit_each_aspect() {
        let extra = |a: f32| (640.0 / super::super::super::widescreen::share(a) - 640.0) / 2.0;
        let (x, px, pw, store) = columns(extra(4.0 / 3.0));
        assert!(x - 60.0 >= 0.0 && px + pw <= 640.0 && store.is_none(), "{x} {px} {pw}");
        let (_, _, pw169, store) = columns(extra(16.0 / 9.0));
        assert!(store.is_none());
        let (x, _, pw219, store) = columns(extra(21.0 / 9.0));
        assert_eq!(pw169, pw219);
        let s = store.expect("21:9 has the store column");
        assert!(x - 60.0 >= -extra(21.0 / 9.0) && s + STORE_W <= 640.0 + extra(21.0 / 9.0));
    }

    /// B632: the Settings picture's pills stay inside the picture and above the row's name, on the 4:3-and-narrower
    /// panel and the 16:9 one, with and without the touch pages.
    #[test]
    fn settings_pills_clear_the_name() {
        let extra = |a: f32| (640.0 / super::super::super::widescreen::share(a) - 640.0) / 2.0;
        for a in [9.0 / 19.5, 3.0 / 4.0, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0] {
            let (_, _, pw, _) = columns(extra(a));
            let (w, h) = (pw - 6.0, PIC_H);
            for n in [super::options::TABS.len() - 1, super::options::TABS.len()] {
                let (cols, tw) = settings_pills(n, w, h);
                let rows = n.div_ceil(cols);
                assert!(cols as f32 * (tw + 10.0) - 10.0 <= w - 20.0 && tw >= 100.0, "{a} {n}: {cols} x {tw}");
                assert!(14.0 + 40.0 * (rows - 1) as f32 + 32.0 <= h - 37.0, "{a} {n}: {rows} rows");
            }
        }
    }

    /// B440: a match comes back to the main screen with Local highlighted; B821: no Rematch row, the Continue card
    /// above it (the last match is Continue's first card).
    #[test]
    fn a_match_comes_back_on_local() {
        let mut m = Menu { screen: Screen::Playing, sel: 3, rematch: true, ..Default::default() };
        m.after_match();
        assert_eq!((m.screen, m.main_rows()[m.sel]), (Screen::Main, Row::Local));
        assert!(m.main_rows().contains(&Row::Continue));
    }

    /// M196: the result screen's Rematch launches the same setup at once; New Match opens the select with the picks
    /// kept, the humans' to be readied again (the computer's stay); nothing chosen leaves the main screen as it was.
    #[test]
    fn result_screen_choice() {
        use crate::play::match_stats::next::{Next, choose};
        let played = || {
            let mut m = Menu { seats: [Some(Dev::Keys), None, None, None], bots: [false, true, false, false], court: 3, rematch: true, ..Default::default() };
            m.players.iter_mut().for_each(|p| p.ready = true);
            (m.players[0].cursor, m.players[1].cursor) = (4, 9);
            m.after_match();
            m
        };
        let mut m = played();
        let mut fx = Vec::new();
        m.after_result(&mut fx);
        assert_eq!((m.screen, fx.len()), (Screen::Main, 0));
        let before = m.args(&[]);
        choose(Next::Rematch);
        m.after_result(&mut fx);
        assert_eq!((m.screen, fx.as_slice(), m.args(&[])), (Screen::Playing, [Effect::Launch].as_slice(), before));
        let mut m = played();
        fx.clear();
        choose(Next::NewMatch);
        m.after_result(&mut fx);
        assert_eq!((m.screen, m.players[0].ready, m.players[1].ready), (Screen::Chars, false, true));
        assert_eq!((m.players[0].cursor, m.players[1].cursor, m.court), (4, 9, 3));
        // taken once
        m.screen = Screen::Main;
        m.after_result(&mut fx);
        assert_eq!(m.screen, Screen::Main);
    }

    /// M195: the Continue card at the head (and every other card too) still clears Quit, the pills at their full
    /// height while it's the only card.
    #[test]
    fn continue_card_clears_quit() {
        use Row::*;
        for (rows, full) in [(vec![Continue, Local, Online, Mods, Settings, Extras, Quit], true), (vec![Continue, Local, Online, Mods, Settings, Extras, ModUpdates, Update, Quit], false)] {
            let (pitch, ph) = pitch(&rows, FOOT - 32.0 - TOP);
            let cards: f32 = rows.iter().map(|r| card_h(*r) + if matches!(r, Update | ModUpdates) { UPDATE_H + 8.0 } else { 0.0 }).sum();
            let end = TOP + 5.0 * pitch + cards;
            if full {
                assert!(end <= FOOT - 32.0 && ph == PILL_H, "{rows:?}: {end} {ph}");
            } else {
                // every card: the pills at the least pitch, the list scrolls
                assert!(pitch < LEAST_PITCH, "{rows:?}: {pitch}");
            }
        }
        let m = super::super::continue_screen::tests::with_saves(2);
        // B816c: the Clubhouse puts Match first and Continue last among its tiles
        assert_eq!(m.main_rows()[0], Local);
        assert!(m.main_rows().contains(&Continue));
    }

    /// M135: with every card up (Continue, Update, Mod updates) the pills close up and shrink so the last card still
    /// clears Quit; with fewer, the pitch is as before (46).
    #[test]
    fn cards_clear_quit() {
        use Row::*;
        let base = [Local, Online, Mods, Settings, Extras];
        for (cards, want) in [(vec![], 46.0), (vec![Update], 46.0), (vec![ModUpdates], 46.0), (vec![Continue, ModUpdates, Update], 0.0)] {
            let mut rows: Vec<Row> = cards.iter().filter(|r| **r == Continue).copied().chain(base).chain(cards.iter().filter(|r| **r != Continue).copied()).collect();
            rows.push(Quit);
            let (pitch, ph) = pitch(&rows, FOOT - 32.0 - TOP);
            if want > 0.0 {
                assert_eq!(pitch, want, "{cards:?}");
            }
            let end = TOP + 5.0 * pitch + cards.iter().map(|r| if *r == Continue { CONTINUE_H + 10.0 } else { UPDATE_H + 8.0 }).sum::<f32>();
            assert!(end <= FOOT - 32.0 && (24.0..=PILL_H).contains(&ph), "{cards:?}: {end} {ph}");
        }
    }

    /// B808: the list menu's Continue card line and panel words say what Continue does, never the saved match's
    /// players or score.
    #[test]
    fn continue_is_generic() {
        let m = super::super::continue_screen::tests::with_saves(2);
        let n = m.saved.list.len();
        for s in [super::super::clubhouse::continue_tagline(n), continue_words(n), continue_words(1)] {
            assert!(!s.contains("Carol") && !s.contains("Will") && !s.contains("30-15") && !s.contains("6-4"), "{s}");
        }
        assert!(continue_words(2).contains("2 games are saved"));
    }

    /// B840: moving down a long list keeps the cursor's row centred, rows showing above and below; at the first and
    /// last rows the list holds at its ends with no blank past them; a mouse resting in it keeps it where it stood.
    #[test]
    fn scrolled_keeps_the_cursor_centred() {
        let hs = [30.0; 20];
        let room = 150.0; // five rows
        let shown = |shift: f32| (0..20).filter(|&i| i as f32 * 30.0 >= shift - 0.5 && i as f32 * 30.0 + 30.0 - shift <= room + 0.5).collect::<Vec<_>>();
        assert_eq!(list_shift(&hs, 0, room, None), 0.0);
        assert_eq!(list_shift(&hs, 2, room, None), 0.0, "held at the top");
        for sel in 2..=17 {
            let rows = shown(list_shift(&hs, sel, room, None));
            assert_eq!(rows, (sel - 2..=sel + 2).collect::<Vec<_>>(), "row {sel} centred");
        }
        assert_eq!(list_shift(&hs, 18, room, None), 450.0, "held at the foot");
        assert_eq!(list_shift(&hs, 19, room, None), 450.0);
        assert_eq!(shown(450.0).last(), Some(&19));
        // uneven rows: still whole rows, the chosen one on view
        let hs = [30.0, 50.0, 30.0, 30.0, 50.0, 30.0, 30.0, 50.0, 30.0];
        for sel in 0..hs.len() {
            let sh = list_shift(&hs, sel, 140.0, None);
            let top: f32 = hs[..sel].iter().sum();
            assert!(hs.iter().scan(0.0, |y, h| { *y += h; Some(*y - h) }).any(|s| s == sh), "{sel}: {sh}");
            assert!(top >= sh && top + hs[sel] - sh <= 140.5, "{sel}: {sh}");
            assert!(sh <= 330.0 - 140.0 + 50.0, "{sel}: no blank past the foot");
        }
        // pointing: stays put while the hovered row shows
        let hs = [30.0; 20];
        assert_eq!(list_shift(&hs, 8, room, Some(150.0)), 150.0);
        assert_eq!(list_shift(&hs, 4, room, Some(150.0)), 120.0);
        assert_eq!(list_shift(&hs, 19, room, Some(900.0)), 450.0);
    }
}
