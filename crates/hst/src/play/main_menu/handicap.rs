//! B40g1 / F105b (concept K23): the per-player handicap. Only 1P sets it locally and only the host online; △ (keyboard
//! L) opens the handicap sheet on a player's card: on the local Ready to play? screen 1P's on any card, in the lobby
//! the host's on the seat it hovers. The sheet sits inside the card: five grade steppers (Serve … Footwork) in the
//! roster meters' look (six steps, the grade letters, S gold and glowing; a changed row shows a faded own-grade letter
//! and pale ghost steps up to it), an All-five row that moves all five at once and the sweet-spot assist. ✕ or △ (Enter
//! / L) saves and closes, ○ (Esc) closes without saving, □ (Tab) resets the player to default (own grades, assist off),
//! unsaved until ✕ / △; the sheet is modal, so □ never takes the player off.
//!
//! The match gets it as `--handicap` words by match slot (`play::handicap`); online the host's sheet sends the grades
//! to the room (`net::Cmd::Grades`), which carries them on the seat to every peer (`netplay::flags`), so every peer's
//! match runs alike. The cards say what changed in a pill; a card its own player can't change says who set it ("Set
//! by 1P", "Set by host").

use super::frame::hex;
use super::legend::Act as Key;
use super::roster::{PX, PY, letter, ringed, rounded, seat};
use super::{CONFIRM_ROWS, Dev, Draw, Effect, Menu, Press, Screen, Text, WHITE, pointer};
use crate::grades::{Grade, Handicap, LETTERS};

/// The five grade categories as the select names them.
pub(super) const CATEGORIES: [&str; 5] = ["Serve", "Stroke", "Volley", "Impact", "Footwork"];
const SHORT: [&str; 5] = ["Serv", "Strk", "Vol", "Imp", "Foot"];
/// The sheet's rows: All five, the five grades, the assist.
const ALL: usize = 0;
const ASSIST: usize = 6;
const ROWS: usize = 7;
/// The top grade, S.
const TOP: u8 = 6;

/// The sheet's look on its dark panel.
const PANEL: u32 = 0x16233a;
const FOCUS: u32 = 0x2a3b5c;
const SOFT: u32 = 0xb8c4d8;
const EMPTY: u32 = 0x31415c;
const SET: u32 = 0xe8743b;

/// F105b: the handicap sheet, open on player `p`'s card: the row the cursor is on, the handicap as it stands unsaved,
/// and the grades the player's card shows with none (`base`, the grades they play at untouched) and their character's
/// own (`stock`), read in each frame from the disc's tables ([`own_grades`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sheet {
    pub p: usize,
    pub row: usize,
    pub draft: Handicap,
    pub base: Option<[u8; 5]>,
    pub stock: Option<[u8; 5]>,
}

/// The grade category `k` plays at under `h` for a player whose grades are `base` untouched.
fn shown(h: &Handicap, base: [u8; 5], k: usize) -> u8 {
    h.chosen(base)[k].unwrap_or(base[k]).min(TOP)
}

/// What a handicap changes, as the cards' pills say it: "No handicap", "All B", "2 grades down", "Footwork D",
/// "3 stats changed", with " · Assist" (alone: "Sweet-spot assist").
pub(super) fn summary(h: &Handicap) -> String {
    let changed: Vec<usize> = (0..5).filter(|&k| h.grades[k] != Grade::Own).collect();
    let grades = match changed.len() {
        0 => None,
        1 => Some(match h.grades[changed[0]] {
            Grade::At(g) => format!("{} {}", CATEGORIES[changed[0]], LETTERS[g.min(TOP) as usize]),
            Grade::Down(n) => format!("{} {n} down", CATEGORIES[changed[0]]),
            Grade::Own => unreachable!(),
        }),
        n => Some(match h.grades {
            [Grade::At(g), ..] if n == 5 && h.grades.iter().all(|&x| x == Grade::At(g)) => format!("All {}", LETTERS[g.min(TOP) as usize]),
            [Grade::Down(d), ..] if n == 5 && h.grades.iter().all(|&x| x == Grade::Down(d)) => format!("{d} grade{} down", if d == 1 { "" } else { "s" }),
            _ => format!("{n} stats changed"),
        }),
    };
    match (grades, h.assist) {
        (None, false) => "No handicap".into(),
        (None, true) => "Sweet-spot assist".into(),
        (Some(g), false) => g,
        (Some(g), true) => format!("{g} · Assist"),
    }
}

/// The sheet's handicap as kept: a grade at the card's own is left as the character's, five grades all alike are the
/// same grade on each, five all lowered by as many (where the card shows the character's own) are that many down, so
/// the pills can say it ([`summary`]).
fn kept(draft: Handicap, base: [u8; 5], stock: Option<[u8; 5]>) -> Handicap {
    let s: [u8; 5] = std::array::from_fn(|k| shown(&draft, base, k));
    let mut out = Handicap { assist: draft.assist, ..Handicap::default() };
    let down: Vec<u8> = (0..5).map(|k| base[k].saturating_sub(s[k])).collect();
    if s != base && s.iter().all(|&g| g == s[0]) {
        out.grades = [Grade::At(s[0]); 5];
    } else if stock == Some(base) && down[0] > 0 && (0..5).all(|k| down[k] == down[0] && s[k] < base[k]) {
        out.grades = [Grade::Down(down[0]); 5];
    } else {
        out.grades = std::array::from_fn(|k| if s[k] == base[k] { Grade::Own } else { Grade::At(s[k]) });
    }
    out
}

/// Moves the sheet's `row` (All five, or a grade) one grade `by` (±1) for a player whose grades are `base` untouched;
/// false at the end of the steps. All five from mixed grades go to the lowest (←) or the highest (→).
fn step_row(draft: &mut Handicap, base: [u8; 5], row: usize, by: i8) -> bool {
    let cur: [u8; 5] = std::array::from_fn(|k| shown(draft, base, k));
    let mut set = |k: usize, g: u8| draft.grades[k] = if g == base[k] { Grade::Own } else { Grade::At(g) };
    if row == ALL {
        let to = if cur.iter().all(|&g| g == cur[0]) {
            let to = cur[0] as i8 + by;
            if !(0..=TOP as i8).contains(&to) {
                return false;
            }
            to as u8
        } else if by > 0 {
            *cur.iter().max().unwrap()
        } else {
            *cur.iter().min().unwrap()
        };
        (0..5).for_each(|k| set(k, to));
        return true;
    }
    let k = row - 1;
    let to = cur[k] as i8 + by;
    if !(0..=TOP as i8).contains(&to) {
        return false;
    }
    set(k, to as u8);
    true
}

/// Player `p`'s grades as their card shows them with no handicap (Everyone's stats and the like in), and their
/// character's own.
fn own_of(m: &Menu, text: &Text, p: usize) -> ([u8; 5], [u8; 5]) {
    let who = m.who(p);
    (super::played_grades::played(m, text, p, who), super::grades_of(text, who))
}

/// F105b: the open sheet's player's grades from the disc's tables, for its steps (the presses have no tables).
pub(super) fn own_grades(mut menu: bevy::prelude::ResMut<Menu>, art: Option<bevy::prelude::Res<super::Art>>) {
    let (Some(s), Some(art)) = (menu.sheet, art) else { return };
    let (base, stock) = own_of(&menu, &art.2, s.p);
    if (s.base, s.stock) != (Some(base), Some(stock))
        && let Some(s) = menu.sheet.as_mut()
    {
        (s.base, s.stock) = (Some(base), Some(stock));
    }
}

/// B616: how a card's footer holds the handicap pill, by the card's inner width: all on one line (caption, the pill,
/// its key, Ready); the pill on a line of its own, the help line and Ready under it; the pill alone, Ready across the
/// line under.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Foot {
    Line,
    Two,
    Small,
}

/// B616: the inner widths (px at 720 lines) [`Foot::Line`] and [`Foot::Two`] need.
const LINE_W: f32 = 520.0;
const TWO_W: f32 = 330.0;

impl Foot {
    /// For a card `inner` units wide.
    pub(super) fn of(inner: f32) -> Foot {
        match inner / PX {
            w if w >= LINE_W => Foot::Line,
            w if w >= TWO_W => Foot::Two,
            _ => Foot::Small,
        }
    }

    pub(super) fn lines(self) -> usize {
        if self == Foot::Line { 1 } else { 2 }
    }
}

/// A pill's fill and ink: orange for a set handicap.
fn pill_look(h: &Handicap) -> ([f32; 3], [f32; 3]) {
    if h.is_none() { (hex(EMPTY), hex(SOFT)) } else { (hex(SET), WHITE) }
}

/// B616 / F105b: player `p`'s handicap in their card's footer `[x, y, w, h]` on the local Ready to play? screen (a
/// ready card): "HANDICAP", a pill that says what changed (a tap opens the sheet), the button that opens it (1P's △ /
/// its key; on another person's card with one set, "Set by 1P"), Ready; stepped down to the card's width ([`Foot`]),
/// `help` (the footer's long and short line) under it on two lines. False: none on this card (the footer as before).
pub(super) fn stepper(d: &mut Draw, m: &Menu, bind: &super::super::controls::Bindings, p: usize, [x, y, w, h]: [f32; 4], help: &[String; 2], soft: [f32; 3]) -> bool {
    use super::roster::{key, key_w};
    if m.online() || m.screen != Screen::Confirm || !m.players[p].ready {
        return false;
    }
    let kind = Foot::of(w);
    let lh = if kind == Foot::Line { h } else { (h - 6.0 * PY) / 2.0 };
    let hc = m.players[p].handicap;
    // the key of the device that opens it: 1P's
    // B1149: none for the on-screen pad's seat on a phone worked by taps (`art_pad`), nor the keyboard's (B1084)
    let dev = match m.lead() {
        Some(Dev::Pad(e)) => m.art_pad(e),
        _ => None,
    };
    let name = super::legend::button_names(dev, Key::Card, bind).first().cloned().unwrap_or_default();
    let tri = bevy::prelude::GamepadButton::North;
    let (ts, gh, cs) = (12.0 * PY, 15.0 * PY, 9.0 * PY);
    // Ready: at the end of the line, or across the second
    let (rs, rw) = (13.0 * PY, 64.0 * PX);
    let ready = match kind {
        Foot::Small => [x, y + lh + 6.0 * PY, w, lh],
        _ => [x + w - rw, if kind == Foot::Line { y } else { y + lh + 6.0 * PY }, rw, lh],
    };
    rounded(d, ready, 10.0, hex(0xffd23f), 128.0);
    d.centred("Ready!", ready[0] + ready[2] / 2.0, ready[1] + (lh - rs) / 2.0, rs, hex(0x0e1a2e));
    // the pill's room on its line
    let right = if kind == Foot::Line { ready[0] - 8.0 * PX } else { x + w };
    let mut cx = x;
    if kind != Foot::Small {
        d.text("HANDICAP", cx, y + (lh - cs) / 2.0, cs, soft);
        cx += d.width("HANDICAP", cs) + 6.0 * PX;
    }
    // another person's card: who set it, where the key goes
    let by_1p = m.seats[p].is_some() && m.seats[p] != m.lead() && !hc.is_none();
    let kw = match dev {
        _ if by_1p => super::roster::chip_w(d, "Set by 1P", gh),
        Some(_) => key_w(d, dev, tri, &name, gh),
        None if super::title_bar::taps_only() => 0.0,
        None => super::roster::chip_w(d, &name, gh),
    };
    let words = summary(&hc);
    let natural = 28.0 * PX + d.width(&words.replace('·', "  "), ts);
    let pill = [cx, y, natural.min(right - kw - 6.0 * PX - cx).max(0.0), lh];
    let (fill, ink) = pill_look(&hc);
    rounded(d, pill, 10.0, fill, 128.0);
    let [px, py, pw, _] = pill;
    super::frame::dotted(d, &words, px + pw / 2.0, py + (lh - ts) / 2.0, ts, (pw - 16.0 * PX).max(0.0), ink, true);
    // its key just after it (a keyboard's on a chip that shows on the card's light panel)
    let at = [px + pw + 6.0 * PX, y + (lh - gh) / 2.0];
    match dev {
        _ if by_1p => super::roster::chip(d, "Set by 1P", at, gh, hex(0xc9bfd6)),
        Some(_) => key(d, dev, tri, &name, at, gh),
        None if super::title_bar::taps_only() => 0.0,
        None => super::roster::chip(d, &name, at, gh, hex(0xc9bfd6)),
    };
    d.hit(pill, pointer::Act::Row(CONFIRM_ROWS + p, open()));
    // the footer's help line under a pill on a line of its own
    if kind == Foot::Two {
        let fw = ready[0] - 8.0 * PX - x;
        let line = if d.width(&help[0], ts) <= fw { &help[0] } else { &help[1] };
        let lw = d.width(line, ts).min(fw);
        d.label(line, x + lw / 2.0, ready[1] + (lh - ts) / 2.0, ts, lw, soft);
    }
    true
}

impl Menu {
    /// F105b: whether `dev` sets handicaps here: 1P's device (locally, and the keyboard beside it on the Ready to
    /// play? screen), the host's (online).
    fn sets_handicaps(&self, dev: Dev) -> bool {
        self.hosts(dev) && (!self.online() || self.net.hosting)
    }

    /// Whether `dev`'s △ opens the handicap sheet on the plate `sel` is on: a local match's ready card, 1P's.
    pub(super) fn can_handicap(&self, dev: Dev) -> bool {
        let q = self.sel.wrapping_sub(CONFIRM_ROWS);
        !self.online() && q < self.players() && self.players[q].ready && self.sets_handicaps(dev)
    }

    /// Player `p`'s handicap as the cards show it: online the room's on its seat (the host's: its grades, else its
    /// old weights), else the Ready to play? screen's.
    pub(super) fn handicap_of(&self, p: usize) -> Handicap {
        match self.net.room.as_ref().filter(|_| self.online()) {
            Some(r) => r.seats.get(p).cloned().flatten().map_or_else(Handicap::default, |s| if s.pick.grades.is_none() { Handicap::from_weights(s.pick.handicap) } else { s.pick.grades }),
            None => self.players[p].handicap,
        }
    }

    /// B40g3: the taken seat whose handicap sheet the host's △ opens in the lobby: the one under the cursor, while
    /// the host arranges (no prompt up, no countdown, not started).
    pub(super) fn lobby_handicap_seat(&self) -> Option<usize> {
        self.lobby_focus().filter(|&i| self.lobby_handicaps(i))
    }

    /// B611: whether the host can set seat `i`'s handicap in the lobby now: it's taken, the host arranges (no prompt
    /// up, no countdown, not started).
    pub(super) fn lobby_handicaps(&self, i: usize) -> bool {
        self.net.hosting
            && !self.net.started
            && self.screen == Screen::Lobby
            && !self.lobby_asking()
            && self.counting() == 0
            && self.net.room.as_ref().is_some_and(|r| r.seats.get(i).is_some_and(|s| s.is_some()))
    }

    /// F105b (was B40g3's L2 / R2): the host's △ on a seat's card in the lobby opens its player's handicap sheet.
    /// False: not a handicap press here.
    pub(super) fn lobby_handicap(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(i) = self.lobby_handicap_seat().filter(|_| k.card) else { return false };
        self.open_sheet(i, out);
        true
    }

    /// F105b: the handicap sheet opened on player `p`'s card, on All five, with their handicap as it stands.
    pub(super) fn open_sheet(&mut self, p: usize, out: &mut Vec<Effect>) {
        self.sheet = Some(Sheet { p, row: ALL, draft: self.handicap_of(p), base: None, stock: None });
        out.push(Effect::Sound(0));
    }

    /// Whether the open sheet still has its card: a ready card on the local Ready to play? screen, a taken seat the
    /// host arranges in the lobby.
    fn sheet_here(&self) -> bool {
        let Some(s) = self.sheet else { return false };
        if self.online() { self.lobby_handicaps(s.p) } else { self.screen == Screen::Confirm && s.p < self.players() && self.players[s.p].ready }
    }

    /// F105b: a press while the sheet is open: it takes them all (another device's do nothing). False: no sheet
    /// (one whose card has gone closes).
    pub(super) fn sheet_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if self.sheet.is_none() {
            return false;
        }
        if !self.sheet_here() {
            self.sheet = None;
            return false;
        }
        if self.sets_handicaps(dev) {
            self.sheet_press(k, out);
        }
        true
    }

    /// F105b: a pointer act while the sheet is open: its rows' (hovering one moves the cursor to it, a tap presses
    /// its arrow or switch) and buttons', nothing else's.
    pub(super) fn sheet_point(&mut self, dev: Dev, act: pointer::Act, tap: bool) -> Option<Vec<Effect>> {
        self.sheet?;
        if !self.sheet_here() {
            self.sheet = None;
            return None;
        }
        let mut out = Vec::new();
        // only 1P's (the host's) pointer works it
        if !self.sets_handicaps(dev) {
            return Some(out);
        }
        match act {
            pointer::Act::Row(r, k) if r < ROWS => {
                if let Some(s) = self.sheet.as_mut() {
                    s.row = r;
                }
                if tap {
                    self.sheet_press(k, &mut out);
                }
            }
            pointer::Act::Press(k) if tap => self.sheet_press(k, &mut out),
            _ => {}
        }
        Some(out)
    }

    /// The sheet's buttons: ↑↓ the row; ←→ its grade(s) one step, the assist on / off; ✕ / △ save and close; ○ close;
    /// □ the player back to default.
    fn sheet_press(&mut self, k: Press, out: &mut Vec<Effect>) {
        let Some(mut s) = self.sheet else { return };
        if k.ok || k.card {
            self.sheet = None;
            return self.save_sheet(s, out);
        }
        if k.back {
            self.sheet = None;
            return out.push(Effect::Sound(1));
        }
        if k.up || k.down {
            s.row = (s.row + if k.down { 1 } else { ROWS - 1 }) % ROWS;
            out.push(Effect::Sound(0));
        } else if (k.left || k.right) && s.row == ASSIST {
            s.draft.assist = !s.draft.assist;
            out.push(Effect::Sound(0));
        } else if k.left || k.right {
            let moved = s.base.is_some_and(|b| step_row(&mut s.draft, b, s.row, if k.right { 1 } else { -1 }));
            out.push(Effect::Sound(if moved { 0 } else { 1 }));
        } else if k.page {
            s.draft = Handicap::default();
            out.push(Effect::Sound(0));
        }
        self.sheet = Some(s);
    }

    /// The sheet's handicap kept on its player: locally on the card, online sent to the room (the seat's old weights
    /// cleared, so its grades stand alone).
    fn save_sheet(&mut self, s: Sheet, out: &mut Vec<Effect>) {
        let h = match s.base {
            Some(b) => kept(s.draft, b, s.stock),
            None => s.draft,
        };
        out.push(Effect::Sound(0));
        if !self.online() {
            self.players[s.p].handicap = h;
            return;
        }
        use super::online::Fx;
        use crate::net::Cmd;
        out.push(Effect::Online(Fx::Net(Cmd::Grades(s.p, h))));
        if self.net.room.as_ref().and_then(|r| r.seats.get(s.p).cloned().flatten()).is_some_and(|seat| seat.pick.handicap != 0) {
            out.push(Effect::Online(Fx::Net(Cmd::Handicap(s.p, 0))));
        }
    }

    /// `--handicap` for the match (menu player → match slot by `order`), none online or with nobody handicapped.
    pub(super) fn handicap_flags(&self, order: &[usize]) -> Vec<String> {
        let mut words = vec![Handicap::default(); order.len()];
        for (p, &m) in order.iter().enumerate() {
            words[m] = self.players[p].handicap;
        }
        match crate::play::handicap::Handicaps::words(&words) {
            Some(f) if !self.online() => vec!["--handicap".into(), f],
            _ => vec![],
        }
    }
}

/// F105b: the legend while the sheet is open (None: it isn't).
pub(super) fn legend(m: &Menu) -> Option<Vec<(Key, &'static str)>> {
    let s = m.sheet.filter(|_| m.sheet_here())?;
    let change = if s.row == ASSIST { "On / Off" } else { "Change" };
    Some(vec![(Key::UpDown, "Move"), (Key::LeftRight, change), (Key::Ok, "Save"), (Key::Card, "Save"), (Key::Page, "Reset"), (Key::Back, "Cancel")])
}

/// What a tap on a card's handicap pill presses on its row: △, the sheet.
fn open() -> Press {
    Press { card: true, ..Default::default() }
}

/// B611: the lobby's handicap pills' taps on top of the seats' (`lobby::over` hits whole cards after the cards drew).
pub(super) fn lift(d: &mut Draw, m: &Menu) {
    let pill = |a: &pointer::Act| m.screen == Screen::Lobby && matches!(*a, pointer::Act::Row(_, k) if k == open());
    let (pills, mut hits): (Vec<_>, Vec<_>) = std::mem::take(&mut d.hits).into_iter().partition(|h| pill(&h.act));
    hits.extend(pills);
    d.hits = hits;
}

/// Player `p`'s handicap pill at the right end of the card's footer `[x, y, w, h]`, saying what changed: on the local
/// Ready to play? screen on each ready card (a tap opens 1P's sheet; another person's card says "Set by 1P" beside
/// it); online for the host on each taken seat's card in the lobby (a tap opens the sheet), for everyone on the lobby
/// and select while one is set ("Set by host" beside it on a guest's). The footer width left of it.
pub(super) fn pill(d: &mut Draw, m: &Menu, p: usize, [x, y, w, h]: [f32; 4]) -> f32 {
    let h_ = m.handicap_of(p);
    let local = !m.online() && m.screen == Screen::Confirm && p < m.players() && m.players[p].ready;
    let host = m.online() && m.lobby_handicaps(p);
    let shown = m.online() && !h_.is_none() && matches!(m.screen, Screen::Lobby | Screen::Chars);
    if !local && !host && !shown {
        return w;
    }
    // read-only: who sets it, in a chip left of the pill (its room kept first)
    let by = match () {
        _ if local && m.seats[p].is_some() && m.seats[p] != m.lead() => Some("Set by 1P"),
        _ if shown && !m.net.hosting => Some("Set by host"),
        _ => None,
    };
    let s = 12.0 * PY;
    let bs = s * 0.85;
    let bw = by.map_or(0.0, |by| d.width(by, bs) + 16.0 * PX + 6.0 * PX);
    // what changed (the bare "Handicap" if that won't fit beside the card's other words)
    let long = summary(&h_);
    let room = (w * 0.7).min(w - bw - 24.0 * PX).max(0.0);
    let mut words = if d.width(&long, s) + 20.0 * PX <= room { long } else { "Handicap".to_string() };
    let mut pw = (d.width(&words, s) + 20.0 * PX).min(w.max(0.0));
    // no room for the chip beside it either: the pill says who set it (orange still says one is)
    let by = match by {
        Some(b) if bw > w - pw - 8.0 * PX - 24.0 * PX => {
            (words, pw) = (b.to_string(), (d.width(b, s) + 20.0 * PX).min(w.max(0.0)));
            None
        }
        b => b,
    };
    let rect = [x + w - pw, y, pw, h];
    let (fill, ink) = pill_look(&h_);
    rounded(d, rect, 10.0, fill, 128.0);
    super::frame::dotted(d, &words, x + w - pw / 2.0, y + (h - s) / 2.0, s, pw - 12.0 * PX, ink, true);
    match () {
        _ if local => d.hit(rect, pointer::Act::Row(CONFIRM_ROWS + p, open())),
        _ if host => {
            if let Some(row) = m.seat_row(p) {
                d.hit(rect, pointer::Act::Row(row, open()));
            }
        }
        _ => {}
    }
    let mut left = w - pw - 8.0 * PX;
    if let Some(by) = by.filter(|_| bw <= left) {
        let bw = bw - 6.0 * PX;
        rounded(d, [x + left - bw, y, bw, h], 10.0, hex(0xc9bfd6), 128.0);
        d.centred(by, x + left - bw / 2.0, y + (h - bs) / 2.0, bs, hex(super::look::INK));
        left -= bw + 6.0 * PX;
    }
    left
}

/// F105b: the open sheet over its player's card (in the lobby, the part of it on view), the card under it dropped.
pub(super) fn sheet_draw(d: &mut Draw, m: &Menu, text: &Text) {
    let Some(s) = m.sheet.filter(|_| m.sheet_here()) else { return };
    let [x, mut y, w, mut h] = m.columns().parts(s.p).card;
    let bottom = m.grid.view[3];
    let top = if m.online() { m.lobby_area()[0] } else { m.grid.view[1] };
    if y < top {
        h -= top - y;
        y = top;
    }
    h = h.min(bottom - y);
    if h <= 0.0 || w <= 0.0 {
        return;
    }
    let r = [x, y, w, h];
    let inside = |q: [f32; 4]| q[0] >= x - 0.5 && q[1] >= y - 0.5 && q[0] + q[2] <= x + w + 0.5 && q[1] + q[3] <= y + h + 0.5;
    d.out.retain(|q| !inside(q.dst));
    d.hits.retain(|hit| !inside(hit.rect));
    let (base, _) = own_of(m, text, s.p);
    sheet(d, m, &s, base, r);
}

/// The sheet in `[x, y, w, h]`: its title and the player's tag, the rows, Reset / Cancel / Save along its foot.
fn sheet(d: &mut Draw, m: &Menu, s: &Sheet, base: [u8; 5], r @ [x, y, w, h]: [f32; 4]) {
    let st = seat(s.p);
    ringed(d, r, 14.0, 3.0, st.ring, hex(PANEL));
    let (pad_x, pad_y) = (10.0 * PX, 8.0 * PY);
    let (ix, iw) = (x + pad_x, w - 2.0 * pad_x);
    let hh = (h * 0.1).clamp(16.0 * PY, 28.0 * PY);
    let fh = (h * 0.09).clamp(16.0 * PY, 26.0 * PY);
    // the title and whose card
    let ts = hh * 0.72;
    let tag = if m.bot(s.p) && !m.online() { "COM".to_string() } else { format!("{}P", s.p + 1) };
    let tw = d.width(&tag, ts * 0.8) + 14.0 * PX;
    rounded(d, [ix + iw - tw, y + pad_y, tw, hh], 8.0, st.ring, 128.0);
    d.centred(&tag, ix + iw - tw / 2.0, y + pad_y + (hh - ts * 0.8) / 2.0, ts * 0.8, WHITE);
    d.label("Handicap", ix + (iw - tw - 6.0 * PX).min(d.width("Handicap", ts)) / 2.0, y + pad_y + (hh - ts) / 2.0, ts, iw - tw - 6.0 * PX, WHITE);
    // the rows, centred in the room between
    let body_top = y + pad_y + hh + 4.0 * PY;
    let body_h = (h - 2.0 * pad_y - hh - fh - 8.0 * PY).max(0.0);
    let rh = (body_h / ROWS as f32).min(46.0 * PY);
    let rows_y = body_top + (body_h - rh * ROWS as f32) / 2.0;
    rows(d, s, base, [ix, rows_y, iw, rh], x, w);
    // the buttons, for a pointer (the legend has the keys)
    let fy = y + h - pad_y - fh;
    let gap = 6.0 * PX;
    let bw = (iw - 2.0 * gap) / 3.0;
    let size = fh * 0.58;
    let buttons: [(&str, Press, bool); 3] = [
        ("Reset", Press { page: true, ..Default::default() }, false),
        ("Cancel", Press { back: true, ..Default::default() }, false),
        ("Save", Press { ok: true, ..Default::default() }, true),
    ];
    for (i, (words, k, main)) in buttons.into_iter().enumerate() {
        let b = [ix + i as f32 * (bw + gap), fy, bw, fh];
        let (fill, ink) = if main { (hex(0xffd23f), hex(0x0e1a2e)) } else { (hex(EMPTY), WHITE) };
        rounded(d, b, 10.0, fill, 128.0);
        d.label(words, b[0] + bw / 2.0, fy + (fh - size) / 2.0, size, bw - 8.0 * PX, ink);
        d.hit(b, pointer::Act::Press(k));
    }
}

/// The sheet's rows from `[ix, y]` across `iw`, each `rh` high (the focus band across the card from `x`, `w` wide).
fn rows(d: &mut Draw, s: &Sheet, base: [u8; 5], [ix, y, iw, rh]: [f32; 4], x: f32, w: f32) {
    let narrow = iw / PX < 230.0;
    let names: [&str; ROWS] = if narrow {
        ["All", SHORT[0], SHORT[1], SHORT[2], SHORT[3], SHORT[4], "Assist"]
    } else {
        ["All five", CATEGORIES[0], CATEGORIES[1], CATEGORIES[2], CATEGORIES[3], CATEGORIES[4], "Sweet-spot assist"]
    };
    let ls = (rh * 0.5).min(14.0 * PY);
    let widest = names[..ASSIST].iter().map(|n| d.width(n, ls)).fold(1.0, f32::max);
    let lw = widest.min(iw * 0.34);
    let size = ls * (lw / widest).min(1.0);
    let aw = d.width("<", size) + 6.0 * PX;
    let lt = rh * 0.9 * PX / PY;
    let ow = lt * if narrow { 0.55 } else { 0.75 };
    let bx = ix + lw + 6.0 * PX + aw;
    let bw = (iw - lw - 6.0 * PX - 2.0 * aw - lt - ow - 4.0 * PX).max(0.0);
    let bh = (rh * 0.34).clamp(3.0 * PY, 10.0 * PY);
    let cur: [u8; 5] = std::array::from_fn(|k| shown(&s.draft, base, k));
    let left = Press { left: true, ..Default::default() };
    let right = Press { right: true, ..Default::default() };
    for row in 0..ROWS {
        let ry = y + rh * row as f32;
        let focus = row == s.row;
        if focus {
            rounded(d, [x + 4.0 * PX, ry, w - 8.0 * PX, rh], 8.0, hex(FOCUS), 128.0);
        }
        let ink = if focus { WHITE } else { hex(SOFT) };
        d.hit([x, ry, w, rh], pointer::Act::Row(row, Press::default()));
        if row == ASSIST {
            let on = s.draft.assist;
            let ps = size * 0.95;
            let pw = d.width("Off", ps) + 22.0 * PX;
            let pill = [ix + iw - pw, ry + rh * 0.15, pw, rh * 0.7];
            rounded(d, pill, 10.0, hex(if on { 0x2f9d58 } else { EMPTY }), 128.0);
            d.centred(if on { "On" } else { "Off" }, pill[0] + pw / 2.0, ry + (rh - ps) / 2.0, ps, WHITE);
            let lw = d.width(names[row], size).min(iw - pw - 8.0 * PX);
            d.label(names[row], ix + lw / 2.0, ry + (rh - size) / 2.0, size, lw, ink);
            d.hit(pill, pointer::Act::Row(row, right));
            continue;
        }
        d.text(names[row], ix, ry + (rh - size) / 2.0, size, ink);
        // the grade it shows (None: All five over mixed grades) and the card's own, ghosted where it changed
        let (g, own) = match row {
            ALL => (cur.iter().all(|&g| g == cur[0]).then_some(cur[0]), None),
            _ => (Some(cur[row - 1]), Some(base[row - 1]).filter(|&o| o != cur[row - 1])),
        };
        let by = ry + (rh - bh) / 2.0;
        match g {
            Some(g) => steps(d, g, own, [bx, by, bw, bh]),
            None => d.centred("mixed", bx + bw / 2.0, ry + (rh - size * 0.9) / 2.0, size * 0.9, hex(SOFT)),
        }
        if focus {
            let at_end = |up: bool| g.is_some_and(|g| if up { g >= TOP } else { g == 0 });
            let arrow = |end: bool| if end { hex(EMPTY) } else { WHITE };
            d.text("<", bx - aw + 2.0 * PX, ry + (rh - size) / 2.0, size, arrow(at_end(false)));
            d.text(">", bx + bw + 4.0 * PX, ry + (rh - size) / 2.0, size, arrow(at_end(true)));
        }
        let lx = ix + iw - lt - ow;
        match g {
            Some(g) => letter(d, g, [lx, ry, lt, rh]),
            None => d.centred("–", lx + lt / 2.0, ry + (rh - size) / 2.0, size, hex(SOFT)),
        }
        if let Some(o) = own {
            let n0 = d.out.len();
            letter(d, o, [lx + lt, ry + rh * 0.2, ow, rh * 0.6]);
            d.out[n0..].iter_mut().for_each(|q| q.alpha *= 0.35);
        }
        d.hit([bx - aw, ry, aw + bw / 2.0, rh], pointer::Act::Row(row, left));
        d.hit([bx + bw / 2.0, ry, bw / 2.0 + aw, rh], pointer::Act::Row(row, right));
    }
}

/// A stepper's six steps F→A in `[x, y, w, h]` for grade `g` (S: all six gold, glowing), the steps up to `own` (the
/// card's own grade, where it changed) pale in its colour.
fn steps(d: &mut Draw, g: u8, own: Option<u8>, [x, y, w, h]: [f32; 4]) {
    use super::roster::{GRADE_COLOURS, S_GLOW, S_GOLD};
    let colour = |g: u8| hex(if g >= TOP { S_GOLD } else { GRADE_COLOURS[g as usize] });
    let gap = 2.0 * PX;
    let sw = ((w - 5.0 * gap) / 6.0).max(0.0);
    if g >= TOP {
        rounded(d, [x - 2.0 * PX, y - 2.0 * PY, w + 4.0 * PX, h + 4.0 * PY], h / 2.0 + 2.0, hex(S_GLOW), 70.0);
    }
    for i in 0..6u8 {
        let (c, alpha) = match own {
            _ if g >= TOP || i <= g => (colour(g), 128.0),
            Some(o) if i <= o => (colour(o), 45.0),
            _ => (hex(EMPTY), 128.0),
        };
        rounded(d, [x + (sw + gap) * i as f32, y, sw, h], h / 2.0, c, alpha);
    }
}

/// F105b: the sheet's shots (`HST_MENU`): `confirm-sheet` (1P's sheet open on their card, Footwork two down and the
/// cursor on it), `confirm-sheet-wide` alike, `confirm-sheet4` (doubles, on 2P's), `confirm-handicapped` (the cards
/// after: 1P two grades down, the computer all B with the assist); `lobby-sheet` (the host's sheet on 2P's
/// card), `lobby-sheet-guest` (a guest's lobby, 3P's handicap set by the host).
pub(super) fn sample(m: &mut Menu, screen: &str) {
    let down2 = Handicap { grades: [Grade::Down(2); 5], assist: false };
    let all_b = Handicap { grades: [Grade::At(4); 5], assist: true };
    let mut fw = Handicap::default();
    fw.grades[4] = Grade::Down(2);
    match screen {
        "confirm-sheet" | "confirm-sheet-wide" | "confirm-handicapped" => {
            (m.doubles, m.bots[1], m.sel) = (false, true, CONFIRM_ROWS);
            m.players.iter_mut().take(2).for_each(|p| p.ready = true);
            if screen == "confirm-handicapped" {
                // 2P a second person on a pad, so their card says who sets it
                (m.bots[1], m.seats[1]) = (false, Some(Dev::Pad(bevy::prelude::Entity::PLACEHOLDER)));
                (m.players[0].handicap, m.players[1].handicap) = (down2, all_b);
            } else {
                m.open_sheet(0, &mut vec![]);
                if let Some(s) = m.sheet.as_mut() {
                    (s.draft, s.row) = (fw, 5);
                }
            }
        }
        "confirm-sheet4" => {
            m.doubles = true;
            (m.bots[2], m.bots[3], m.sel) = (true, true, CONFIRM_ROWS + 1);
            m.players.iter_mut().for_each(|p| p.ready = true);
            m.players[3].handicap = all_b;
            m.open_sheet(1, &mut vec![]);
            if let Some(s) = m.sheet.as_mut() {
                (s.draft, s.row) = (down2, ALL);
            }
        }
        "lobby-sheet" | "lobby-sheet-guest" => {
            let i = if screen == "lobby-sheet" { 1 } else { 2 };
            if let Some(r) = m.net.room.as_mut()
                && let Some(Some(seat)) = r.seats.get_mut(i)
            {
                seat.pick.grades = fw;
            }
            if screen == "lobby-sheet" {
                m.sel = m.seat_row(1).unwrap_or(m.sel);
                m.open_sheet(1, &mut vec![]);
                if let Some(s) = m.sheet.as_mut() {
                    s.row = 5;
                }
            } else {
                (m.net.hosting, m.net.me) = (false, "k51qzi5uqu5d".into());
            }
        }
        _ => {}
    }
}

#[cfg(test)]
#[path = "handicap_tests.rs"]
mod tests;
