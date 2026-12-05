//! B938: the online lobby's Mode menu, the one way the host changes the lobby's mode. Every mode at once, grouped:
//! Match (Singles, Doubles), Tournament (Singles, Doubles), Team up (Gauntlet, Challenge, Daily challenge). The host's
//! mode pill (□/△, Tab or a tap) opens it on the lobby's mode now, which carries a dot; the arrows move across and
//! between the groups, ✕ (or a tap) picks, ○ (or a press off the box; the button bar says so) closes it with the lobby
//! as it was. Everyone stays in the lobby.
//!
//! F82 (concept K19, option C): today's menu tidied: every pill the same small size on one column grid, the group
//! headings on the left, Daily challenge's words whole, no Cancel pill.
//!
//! A cup lobby opened from the Clubhouse's Tournament tile (or the list menu's Host Tournament) shows the menu over the
//! host's Who's playing?, on Tournament, before the cup's format is set; a doubles cup's teams are a machine's people,
//! a friend alone on their machine with a computer partner.

use super::super::pointer::{Act, OK};
use super::super::{Anchor, Draw, Effect, Menu, Press, Screen, Tex};
use super::Fx;
use crate::net::daily::TEAM_DAILY;
use crate::net::{Cmd, TEAM_CHALLENGE, TEAM_GAUNTLET};

/// A choice on the Mode menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::play::main_menu) enum Choice {
    /// A plain match lobby, doubles or not.
    Match(bool),
    /// A Tournament lobby, its cup doubles or not.
    Tour(bool),
    /// A team-up lobby in that mode.
    Team(u8),
}

type Group = (&'static str, &'static [(&'static str, Choice)]);

/// The menu's groups, top to bottom: heading, then each choice's words.
const GROUPS: [Group; 3] = [
    ("Match", &[("Singles", Choice::Match(false)), ("Doubles", Choice::Match(true))]),
    ("Tournament", &[("Singles", Choice::Tour(false)), ("Doubles", Choice::Tour(true))]),
    ("Team up", &[("Gauntlet", Choice::Team(TEAM_GAUNTLET)), ("Challenge", Choice::Team(TEAM_CHALLENGE)), ("Daily challenge", Choice::Team(TEAM_DAILY))]),
];

/// The choices in reading order (the cursor and a tap's row are a place on it).
fn choices() -> impl Iterator<Item = (usize, usize, &'static str, Choice)> {
    GROUPS.iter().enumerate().flat_map(|(g, (_, cs))| cs.iter().enumerate().map(move |(c, &(w, ch))| (g, c, w, ch)))
}

/// Choice `i` in reading order.
pub(in crate::play::main_menu) fn choice(i: usize) -> Option<Choice> {
    choices().nth(i).map(|(.., ch)| ch)
}

/// How many choices there are.
#[cfg(test)]
pub(in crate::play::main_menu) fn count() -> usize {
    choices().count()
}

/// The place of `ch` in reading order.
pub(in crate::play::main_menu) fn place(ch: Choice) -> usize {
    choices().position(|(.., c)| c == ch).unwrap_or(0)
}

/// The group and column of place `i` (for the checks).
#[cfg(test)]
pub(super) fn spot_of(i: usize) -> (usize, usize) {
    spot(i)
}

/// The group and column of place `i`.
fn spot(i: usize) -> (usize, usize) {
    choices().nth(i).map_or((0, 0), |(g, c, ..)| (g, c))
}

/// An arrow press on the menu: ← → within a group, ↑ ↓ to the group above or below (round from the last to the first),
/// on the nearest column.
pub(in crate::play::main_menu) fn move_cursor(k: Press, sel: &mut usize, out: &mut Vec<Effect>) {
    let (mut g, mut c) = spot(*sel);
    let n = GROUPS.len();
    if k.up || k.down {
        g = if k.down { (g + 1) % n } else { (g + n - 1) % n };
    } else if k.left && c > 0 {
        c -= 1;
    } else if k.right {
        c += 1;
    } else {
        return;
    }
    c = c.min(GROUPS[g].1.len() - 1);
    let to = choices().position(|(gg, cc, ..)| (gg, cc) == (g, c)).unwrap_or(*sel);
    if to != *sel {
        *sel = to;
        out.push(Effect::Sound(0));
    }
}

impl Menu {
    /// The lobby's mode now (over the host's Who's playing?: Tournament in the page's format).
    pub(super) fn mode_now(&self) -> Option<Choice> {
        if self.mode_menu_page_up() {
            return Some(Choice::Tour(self.tour.entry.rules.doubles));
        }
        let r = self.net.room.as_ref()?;
        Some(match r.team {
            0 if r.tour => Choice::Tour(self.net.team.cup_doubles),
            0 => Choice::Match(r.doubles),
            m => Choice::Team(m),
        })
    }

    /// The host's mode pill (□/△, Tab or a tap): the Mode menu over the lobby, on its mode now.
    pub(super) fn mode_menu_open(&mut self, out: &mut Vec<Effect>) {
        // B930: over the host's Who's playing? the menu is up already: one popup
        if self.mode_menu_page_up() {
            return;
        }
        let Some(now) = self.mode_now() else { return };
        self.team_ask(out);
        self.net.ask_row = place(now);
    }

    /// A press on the Mode menu over the lobby: the arrows move, ✕ picks (the lobby changes mode for everyone, its people
    /// kept), ○ closes it.
    pub(super) fn mode_menu_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        if !self.net.team.ask {
            return;
        }
        move_cursor(k, &mut self.net.ask_row, out);
        if !k.ok && !k.back {
            return;
        }
        let pick = if k.back { None } else { choice(self.net.ask_row) };
        if let Some(Choice::Tour(doubles)) = pick {
            return self.mode_menu_cup(doubles, out);
        }
        self.mode_menu_closed();
        let Some(pick) = pick.filter(|&p| self.mode_now() != Some(p)) else {
            // ○, or the mode it's in already: nothing changes, a run under way kept
            return out.push(Effect::Sound(1));
        };
        // the lobby's pages close on a mode change (a run under way with them)
        self.team_pages_off();
        self.net.team.on = false;
        out.extend([Effect::Sound(2), Effect::Online(Fx::Net(mode_cmd(pick)))]);
    }

    /// Tournament: Singles or Doubles picked over the lobby: the menu closes, then the lobby goes to Tournament with
    /// that cup, or in Tournament already only the cup's format changes.
    fn mode_menu_cup(&mut self, doubles: bool, out: &mut Vec<Effect>) {
        self.mode_menu_closed();
        let tour = self.net.room.as_ref().is_some_and(|r| r.tour);
        let word = |d: bool| if d { "doubles" } else { "singles" };
        if tour && self.tour.cup.is_some() && doubles != self.net.team.cup_doubles {
            // a cup under way keeps the format it was drawn with
            self.net.status = format!("The cup under way stays {}.", word(!doubles));
            return out.push(Effect::Sound(1));
        }
        // the host's Who's playing? already up: its lines paired (or split) for the format, or the format kept when
        // its people don't fit (more than a singles cup holds)
        if self.tour.online && self.tour.cup.is_none() && self.tour.entry.rules.doubles != doubles && !self.tour.entry.toggle_doubles() {
            self.net.status = format!("Too many people for {}: the cup stays {}.", word(doubles), word(!doubles));
            return out.push(Effect::Sound(1));
        }
        self.net.team.cup_doubles = doubles;
        if tour {
            return out.push(Effect::Sound(2));
        }
        // into Tournament (out of team-up, the lobby's pages closing as on any mode change)
        self.team_pages_off();
        self.net.team.on = false;
        out.extend([Effect::Sound(2), Effect::Online(Fx::Net(Cmd::Tour(true)))]);
    }

    /// The Mode menu over the lobby closed: back on the screen and row it was opened from.
    fn mode_menu_closed(&mut self) {
        self.net.team.ask = false;
        if let Some((screen, sel)) = self.net.team.from.take() {
            (self.screen, self.sel) = (screen, sel);
        }
    }

    /// F76: a cup lobby opened from the Clubhouse's Tournament tile or the list menu's Host Tournament (`club_online`):
    /// the Mode menu over the host's Who's playing?, on Tournament in the page's format.
    pub(super) fn mode_menu_page_open(&mut self) {
        self.net.team.format_page = Some(place(Choice::Tour(self.tour.entry.rules.doubles)));
        // B930: the one popup up: no Mode menu left open over the lobby under it
        (self.net.team.ask, self.net.team.from) = (false, None);
    }

    /// B930: whether the Mode menu over the host's Who's playing? is up (`mode_menu_page_open`).
    pub(super) fn mode_menu_page_up(&self) -> bool {
        self.net.team.format_page.is_some() && self.screen == Screen::Tournament && self.net.hosting && self.cup_page()
    }

    /// A press on the Mode menu over the host's Who's playing?: Tournament's Singles or Doubles pair (or split) the
    /// page's lines; Match or a Team up mode leave the page for the lobby in that mode; ○ closes the menu,
    /// the cup as the page has it.
    pub(super) fn mode_menu_page_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        let Some(mut row) = self.net.team.format_page else { return };
        move_cursor(k, &mut row, out);
        self.net.team.format_page = Some(row);
        if !k.ok && !k.back {
            return;
        }
        let pick = if k.back { None } else { choice(row) };
        match pick {
            None => {
                self.net.team.format_page = None;
                out.push(Effect::Sound(1));
            }
            Some(Choice::Tour(doubles)) => {
                if self.tour.entry.rules.doubles != doubles && !self.tour.entry.toggle_doubles() {
                    // more people on the page than a singles cup holds: the menu stays up, the reason on the status line
                    self.net.status = "Too many people for singles: the cup stays doubles.".into();
                    return out.push(Effect::Sound(1));
                }
                self.net.team.cup_doubles = doubles;
                self.net.team.format_page = None;
                out.push(Effect::Sound(2));
            }
            Some(pick) => {
                // off the cup's page, into the lobby in the mode picked
                self.net.team.format_page = None;
                (self.tour.online, self.tour.lobby_page) = (false, false);
                (self.screen, self.sel) = (Screen::Lobby, 0);
                self.net.team.on = false;
                out.extend([Effect::Sound(2), Effect::Online(Fx::Net(mode_cmd(pick)))]);
            }
        }
    }
}

/// What the lobby is told for a choice (Doubles leaves Tournament and team-up too; a Tournament's format is set first).
fn mode_cmd(ch: Choice) -> Cmd {
    match ch {
        Choice::Team(m) => Cmd::TeamUp(m),
        Choice::Tour(_) => Cmd::Tour(true),
        Choice::Match(d) => Cmd::Doubles(d),
    }
}

/// The menu's box in its own units before it's shrunk to the room it has: the title, then each group a heading over
/// one row of pills, then the note.
const W: f32 = 400.0;
const MARGIN: f32 = 14.0;
const TITLE: f32 = 36.0;
const HEAD: f32 = 16.0;
const PILL: f32 = 22.0;
const GROUP: f32 = HEAD + PILL + 10.0;
const NOTE: f32 = 24.0;
const H: f32 = TITLE + GROUP * GROUPS.len() as f32 + NOTE;
/// Columns on the grid every group's pills sit on (the most a group has), and the gap between them.
const COLUMNS: usize = 3;
const GAP: f32 = 8.0;
/// The words' size on every pill, at most: smaller only if the longest choice wouldn't fit whole beside the dot.
const WORDS: f32 = 12.0;

/// Each pill's width (all the same) in the box's own units.
fn pill_w() -> f32 {
    (W - 2.0 * MARGIN - GAP * (COLUMNS - 1) as f32) / COLUMNS as f32
}

/// The room a choice's words have on a pill `h` high and `w` wide: the dot's room kept clear on both sides, so the
/// words stay centred.
fn words_room(w: f32, h: f32) -> f32 {
    w - 1.6 * h
}

/// Each choice's pill (in reading order) for the box `[sx, sy, _, _]` shrunk by `k`: one size, left-aligned on the
/// same columns in every group.
fn pills([sx, sy, ..]: [f32; 4], k: f32) -> Vec<[f32; 4]> {
    let w = pill_w();
    choices()
        .map(|(g, c, ..)| {
            let top = TITLE + GROUP * g as f32 + HEAD;
            [sx + (MARGIN + (w + GAP) * c as f32) * k, sy + top * k, w * k, PILL * k]
        })
        .collect()
}

/// The Mode menu: centred down `room` (top, bottom) and shrunk to fit it, never stretched; `sel` gold, the mode `now`
/// marked with a dot. ○ (shown in the button bar) or a press off the box closes it.
pub(super) fn draw_menu(d: &mut Draw, room: [f32; 2], sel: usize, now: Option<Choice>) {
    draw_menu_help(d, room, sel, now, "The dot is the mode now. Everyone stays in the lobby.");
}

/// F81: [`draw_menu`] with its own `help` line under the choices (the local roster's).
pub(in crate::play::main_menu) fn draw_menu_help(d: &mut Draw, room: [f32; 2], sel: usize, now: Option<Choice>, help: &str) {
    use super::super::{BROWN, CREAM, INK, WHITE};
    d.popup(Some(Act::Press(Press { back: true, ..Default::default() })));
    let [top, bottom] = room;
    let k = ((bottom - top) / H).min(1.0);
    let (sw, sh) = (W * k, H * k);
    let b = [320.0 - sw / 2.0, (top + bottom) / 2.0 - sh / 2.0, sw, sh];
    let [sx, sy, ..] = b;
    d.box3(b, 14.0 * k, [Some(INK), Some(WHITE), Some(CREAM)], 128.0);
    d.label("Mode", sx + sw / 2.0, sy + 12.0 * k, 16.0 * k, sw - 2.0 * MARGIN * k, BROWN);
    for (g, (head, _)) in GROUPS.iter().enumerate() {
        d.text(head, sx + (MARGIN + 4.0) * k, sy + (TITLE + GROUP * g as f32) * k, 11.0 * k, BROWN);
    }
    // one size for every pill's words: the longest choice whole beside the dot
    let room_w = words_room(pill_w(), PILL);
    let longest = choices().map(|(.., w, _)| d.width(w, WORDS)).fold(0.0, f32::max);
    let size = WORDS * (room_w / longest.max(1.0)).min(1.0) * k;
    for (i, (rect, (.., words, ch))) in pills(b, k).into_iter().zip(choices()).enumerate() {
        let [x, y, w, h] = rect;
        super::super::side_button(d, rect, "", sel == i, false);
        d.label(words, x + w / 2.0, y + (h - size) / 2.0, size, words_room(w, h), WHITE);
        if now == Some(ch) {
            let r = h * 0.3;
            d.disc([x + h * 0.4, y + (h - r) / 2.0, r, r], [40.0, 110.0, 50.0]);
        }
        d.hit(rect, Act::Row(i, OK));
    }
    d.label(help, sx + sw / 2.0, sy + sh - 20.0 * k, 10.0 * k, sw - 2.0 * MARGIN * k, BROWN);
}

/// F76: the Mode menu over the host's Who's playing? (`mode_menu_page_open`), dimming the page; any other screen
/// nothing.
pub(super) fn draw_page(d: &mut Draw, m: &Menu, room: [f32; 2]) {
    let Some(row) = m.net.team.format_page.filter(|_| m.mode_menu_page_up()) else { return };
    d.anchor = Anchor::Span;
    d.q(Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 64.0);
    d.anchor = Anchor::Centre;
    draw_menu(d, room, row, m.mode_now());
}
