//! B449: the lobby, v4 (ours, the approved board "Concept v4: Lobby"); M121: one screen with the character select, as
//! the M120 mockup has it. The select's columns (`roster::chars`: this machine's players' rosters, the other seats'
//! compact cards) are the lobby's seats, on the online select (`Screen::Chars`, this machine's players picking) and on
//! the lobby (`Screen::Lobby`, the cursor on the lobby's own items) alike: going between them only moves the cursor.
//! Along the top the title, Copy link, the host's Public / Private, the code pill (CODE and the join code, the relay's
//! chip; ✕ copies the link as Copy link does) and the Singles / Doubles button (the host's □ or ✕ switches). On the
//! lobby a seat's card takes the cursor (the host's △ on another's takes the player off, its hint on the card; a carried card says where it
//! goes). Under the columns the scoreboard strip: Court (✕ opens the court select), Umpire (✕ opens the umpire
//! select), Sets, Games and Mods (the host's ✕ steps them on; a tap on their ‹ › halves steps them back or on). Along
//! the bottom Leave, and the host's big Start ("n of N ready · who is
//! still picking") or a guest's Ready / Not ready. What the buttons do is only in the legend strip.

use super::super::frame::{self, Cell, Thumb};
use super::super::Press;
use super::super::roster::{self, PX, PY};
use super::super::settings_pill;
use super::super::ui_icons::UiIcon;
use super::super::{Draw, Menu, Screen, WHITE};
use super::{Act, Item, OK, SETTINGS, long_code, shared};
use crate::net::Room;
use bevy::prelude::default;

#[path = "pill_lift.rs"]
mod pill_lift;

#[path = "lobby_scale.rs"]
pub(in super::super) mod scale;
#[path = "lobby_scroll.rs"]
pub(in super::super) mod scroll;

/// The strip's settings in its order: court, umpire, sets, games, mods; then the top bar's Singles / Doubles.
pub(in super::super) const SIDE: [Item; SETTINGS + 1] = [Item::Set(0), Item::Set(1), Item::Set(2), Item::Set(3), Item::Set(4), Item::Set(5), Item::Mode];

/// Seat `i`'s state on its plate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) enum State {
    Open,
    /// On the select (or its live place not ready yet).
    Picking,
    /// Picked, not readied (a guest's Ready).
    Waiting,
    Ready,
}

/// Seat `i`'s state: a computer's is ready; a person's picking while on the select, else ready once readied (the host:
/// once picked; it starts the match).
pub(in super::super) fn state(r: &Room, i: usize) -> State {
    let Some(s) = r.seats.get(i).and_then(Option::as_ref) else { return State::Open };
    if !s.human() {
        return State::Ready;
    }
    if r.picking.contains(&s.peer) || r.live_of(i).is_some_and(|l| !l.ready) {
        State::Picking
    } else if s.peer == "host" || r.ready.contains(&s.peer) {
        State::Ready
    } else {
        State::Waiting
    }
}

/// The ready seats and all of them, for Start's "n of N ready" (F69: a team-up room's people's seats only).
pub(in super::super) fn ready_count(r: &Room) -> (usize, usize) {
    let seats = || (0..r.seats.len()).filter(|&i| super::team_cards::counted(r, i));
    (seats().filter(|&i| state(r, i) == State::Ready).count(), seats().count())
}

/// B911: the title tab's words' width the top bar keeps room for left of Copy link (window units): the widest the tab
/// reads online ("Online lobby", "Find a lobby", "Join by code"; a Clubhouse tile's name is shorter).
const TITLE_W: f32 = 180.0;
/// The top bar's buttons' height (mockup px).
const BAR_H: f32 = 30.0;

/// The top bar's buttons' top on a view whose top is `t`: under the shared title band, centred in the rest of the top
/// bar (B911); B1098: `h` high (a phone's taller ones, `settings_pill::phone_scale`).
fn bar_top(t: f32, h: f32) -> f32 {
    use super::super::look::{BAND, TOP_BAR};
    t + BAND + (TOP_BAR * PY - BAND - h) / 2.0
}

/// The code pill's narrowest and widest place (mockup px): on a narrow view it gives way to the title tab first.
const CODE_W: [f32; 2] = [100.0, 330.0];
/// B1007: its narrowest beside the Settings pill on a touch screen (a 4:3 tablet): the code alone, no caption or chip.
const CODE_W_TOUCH: f32 = 56.0;

/// B1098: the code pill's narrowest place (mockup px) beside the Settings pill for a top bar `h` high: room for the
/// code alone at that height (`online::corner_fit`'s least, two heights, and a little over).
fn code_least(h: f32) -> f32 {
    CODE_W_TOUCH.max(2.0 * h / PX + 4.0)
}

impl Menu {
    /// M121: the lobby's rows under the select's columns (the strip; Leave, Start), across the columns'
    /// width; its `stage` is the columns' view.
    pub(in super::super) fn lobby_foot(&self) -> frame::Geo {
        self.lobby_foot_at(self.lobby_rows())
    }

    /// B975a: [`Self::lobby_foot`] in the rows area laid out as `rows` (`scroll`): `extra` taller, `off` scrolled up.
    pub(in super::super) fn lobby_foot_at(&self, rows: scroll::Rows) -> frame::Geo {
        let [_, t, _, b] = self.grid.view;
        let b = b + rows.extra;
        let band = super::top_h(self);
        // B616: local, the confirm screen's cells (Markers and Rules, no Mods)
        let [left, right] = self.lobby_sides();
        let mut g = frame::foot([left, t + band, self.foot_right(right), b], !self.online());
        // B936b: the columns over the rows still the whole width
        g.stage[2] = right - g.stage[0];
        g.court = g.stage;
        scroll::shift(&mut g, rows.off);
        g
    }

    /// B952: the left and right edges of the lobby's columns and rows: the view's, in by the margin, and on a touch
    /// screen on its side online, between the touch pad's stick and its face buttons (so no card, cell or Start sits
    /// under them; the top bar over them keeps the whole width).
    pub(in super::super) fn lobby_sides(&self) -> [f32; 2] {
        let [l, _, r, _] = self.grid.view;
        let (left, right) = (l + roster::MARGIN * PX, r - roster::MARGIN * PX);
        let reach = &self.grid.reach;
        match (reach.stick, reach.face) {
            (Some(stick), Some(face)) if self.online() => [left.max(stick[2] + 4.0), right.min(face[0] - 4.0)],
            _ => [left, right],
        }
    }

    /// B936b: where the lobby's rows (the cells and Start) end on a view whose room ends at `right`: left of the touch
    /// pad's face buttons on a screen on its side, so ✕'s word isn't over Start.
    fn foot_right(&self, right: f32) -> f32 {
        let face = self.grid.reach.face_left.filter(|_| self.online());
        face.map_or(right, |f| right.min(f - 4.0))
    }

    /// B936b: how far the lobby's top bar drops on a touch screen on its side, so the pad's words aren't over it; B952:
    /// the title band and tab with it (`title_bar::dropped`), the band's top just under the touch pad's shoulder row
    /// (L1, R1, Select, Start). 0 without the pad.
    pub(in super::super) fn pad_drop(&self) -> f32 {
        let Some(row) = self.grid.reach.row else { return 0.0 };
        (row + 2.0 * PY - self.grid.view[1]).max(0.0)
    }

    /// M121: the top bar's buttons, right to left: Singles / Doubles, the code pill's place (the pill right-aligned
    /// in it, as wide as its words), the host's Public (a browser's LAN host's Paste), Copy link. Fixed widths, so the
    /// arrows and the taps agree with what's drawn. `[code, copy, public, mode]`.
    pub(in super::super) fn lobby_bar(&self) -> [[f32; 4]; 4] {
        let [_, t, r, _] = self.grid.view;
        // B911: under the shared title band, right of its tab (`online::top`; the relay's notice band under them)
        // B1098: on a phone each button as tall as the select's Back pill, `s` wider (as far as the row has room)
        let s = self.lobby_bar_scale();
        let h = BAR_H * PY * settings_pill::phone_scale(self);
        let y = bar_top(t, h);
        let tab = self.lobby_tab_end();
        let y = y + self.pad_drop();
        let mode = [r - roster::MARGIN * PX - 140.0 * PX * s, y, 140.0 * PX * s, h];
        let (copy_w, public_w) = (104.0 * PX * s, if self.net.hosting { 96.0 * PX * s } else { 0.0 });
        // B1007: on a touch screen room for the Settings pill left of Copy link, the code pill giving way first
        let (gear, least) = if self.settings_pill_room() { (settings_pill::LOBBY_W * PX * s + 8.0 * PX, code_least(h)) } else { (0.0, CODE_W[0]) };
        let room = mode[0] - 12.0 * PX - tab - copy_w - public_w - gear - 16.0 * PX;
        let code_w = room.clamp(least * PX, CODE_W[1] * PX);
        let code = [mode[0] - 12.0 * PX - code_w, y, code_w, h];
        let public = [code[0] - 8.0 * PX - public_w, y, public_w, h];
        let copy = [public[0] - if public_w > 0.0 { 8.0 * PX } else { 0.0 } - copy_w, y, copy_w, h];
        [code, copy, public, mode]
    }

    /// B1007: where the title tab ends in the top bar's row (the room right of it is the buttons').
    pub(in super::super) fn lobby_tab_end(&self) -> f32 {
        self.tab_end_at(BAR_H * PY * settings_pill::phone_scale(self))
    }

    /// Where the title tab ends in the row of top bar buttons `h` high.
    fn tab_end_at(&self, h: f32) -> f32 {
        let [l, t, _, _] = self.grid.view;
        l + super::super::title_bar::Trap::tab(TITLE_W).sides(bar_top(t, h) - t).1 + 12.0 * PX
    }

    /// B1098: how much wider than the mockup the top bar's buttons are drawn (their words as much bigger): a phone's
    /// growth (`settings_pill::phone_scale`, which their height always takes), less where a big Menu Size leaves the
    /// row too little room for them all at the code pill's narrowest; never narrower than the mockup's.
    fn lobby_bar_scale(&self) -> f32 {
        let most = settings_pill::phone_scale(self);
        if most <= 1.0 {
            return most;
        }
        let r = self.grid.view[2] - roster::MARGIN * PX;
        let room = r - self.lobby_tab_end();
        let public = if self.net.hosting { 96.0 + 8.0 } else { 0.0 };
        let gear = if self.settings_pill_room() { settings_pill::LOBBY_W + 8.0 } else { 0.0 };
        // what grows (mode, copy, public, gear) and what doesn't (the gaps, the code at its narrowest)
        let grows = (140.0 + 104.0 + public + gear) * PX;
        let gaps = (12.0 + 16.0) * PX + code_least(BAR_H * PY * most) * PX;
        ((room - gaps) / grows).clamp(1.0, most)
    }

    /// B1007: the Settings pill's place on a touch screen: left of Copy link (`lobby_bar` leaves it room).
    pub(in super::super) fn lobby_settings(&self) -> [f32; 4] {
        let [_, copy, _, _] = self.lobby_bar();
        let w = settings_pill::LOBBY_W * PX * self.lobby_bar_scale();
        [copy[0] - 8.0 * PX - w, copy[1], w, copy[3]]
    }

    /// The lobby's frame: the foot, the top bar's buttons, a plate a seat (its column or compact card on the select).
    pub(in super::super) fn lobby_geo(&self) -> frame::Geo {
        let mut g = self.lobby_foot();
        let c = self.columns();
        g.plates = (0..c.n).map(|p| c.parts(p).card).collect();
        [g.code, g.copy, g.public, g.mode] = self.lobby_bar();
        g.pill = g.code;
        if self.net.hosting && self.net.room.as_ref().is_some_and(|r| r.resume.is_some()) {
            resume_split(&mut g);
        }
        g
    }

    /// M197: the host's Match picker (Resume / New match) at the head of the bottom bar, while it has a saved match.
    pub(in super::super) fn lobby_match(&self) -> [f32; 4] {
        let mut g = self.lobby_foot();
        resume_split(&mut g)
    }

    /// Seat `i` is this machine's player's.
    pub(in super::super) fn mine(&self, i: usize) -> bool {
        let me = self.me();
        self.net.room.as_ref().is_some_and(|r| r.seats.get(i).is_some_and(|s| s.as_ref().is_some_and(|s| s.peer == me)))
    }

    /// This machine's peer id in the room.
    pub(in super::super) fn me(&self) -> &str {
        if self.net.me.is_empty() && self.net.hosting { "host" } else { self.net.me.as_str() }
    }

    /// Where `items` are drawn.
    pub(in super::super) fn lobby_rects_geo(&self) -> Vec<[f32; 4]> {
        let g = self.lobby_geo();
        self.items()
            .iter()
            .map(|it| match *it {
                Item::Seat(i) => g.plates.get(i).copied().unwrap_or_default(),
                Item::Set(i) => g.cells[i.min(5)],
                Item::Mode => g.mode,
                Item::Button("Start" | "Ready") => g.start,
                Item::Button("Code") => g.code,
                Item::Button("Copy Link") => g.copy,
                Item::Button("Public" | "Paste") => g.public,
                Item::Button("Match") => self.lobby_match(),
                Item::Button(_) => g.back,
            })
            .collect()
    }
}

/// M121: the lobby around the select's columns (`roster::chars` draws them on both screens, then this): the top bar's
/// buttons; on the lobby each seat's focus and a carried card; the strip; Leave and Start.
/// While this machine's players pick (`Screen::Chars`) none of it has the cursor, and a tap reaches the settings, the
/// code and Leave (`Act::Lobby`), not the seats, Start or Ready (the players ready on the select first).
pub(in super::super) fn over(d: &mut Draw, m: &Menu) {
    let lobby = m.screen == Screen::Lobby;
    let items = m.items();
    let g = m.lobby_geo();
    let at = |it: Item| items.iter().position(|x| *x == it);
    let on = |it: Item| lobby && !m.lobby_asking() && at(it).is_some_and(|k| k == m.sel);
    let hit = |d: &mut Draw, it: Item, rect: [f32; 4], k: Press| {
        let Some(i) = at(it) else { return };
        if lobby {
            d.hit(rect, Act::Row(i, k));
        } else if !matches!(it, Item::Seat(_) | Item::Button("Start" | "Ready")) {
            d.hit(rect, Act::Lobby(i, k));
        }
    };
    let rm = m.net.room.as_ref();
    // B548: the room this machine would host only before one has come (`room` builds every pick's wire)
    let own;
    let r = match rm {
        Some(r) => r,
        None => {
            own = m.room();
            &own
        }
    };
    top_bar(d, m, r, &g, &on, &hit);
    // B975a: under the top bar, cut to the rows area where it scrolls
    let from = scroll::mark(d);
    // the seats: on the lobby the cursor, a carried card over the select's own columns
    let s = g.k * g.s;
    for (i, &rect) in g.plates.iter().enumerate().filter(|_| lobby) {
        let Some(r) = rm else { break };
        hit(d, Item::Seat(i), rect, OK);
        if on(Item::Seat(i)) {
            frame::focus(d, rect, 14.0 * PX, 4.0 * PX, 3.0 * PX);
        }
        carried(d, m, r, i, rect, s);
    }
    // B611: a host's tap on a card's handicap pill steps it, not the card under it
    super::super::handicap::lift(d, m);
    pill_lift::lift(d, m);
    strip(d, m, rm, &g, &on, &hit);
    start_button(d, m, rm, &g, &items, &on);
    if let Some(r) = rm {
        resume(d, m, r, &g, &on, &hit);
    }
    scroll::clip(d, m, from);
    scroll::bar(d, m);
}

/// M197: the Match picker's width (mockup px) at the head of the bottom bar.
const MATCH_W: f32 = 190.0;

/// M197: room for the Match picker at the head of the bottom bar, taken from `g`: Start alone on its row gives up its
/// left end; Start ending the strip's row, the strip's cells close up right of it. Its rect.
fn resume_split(g: &mut frame::Geo) -> [f32; 4] {
    let [sx, sy, sw, sh] = g.start;
    let (want, gap) = (MATCH_W * PX, 12.0 * PX);
    if let Some(row) = g.panels.iter().position(|p| p[1] == sy) {
        let [px, py, pw, ph] = g.panels[row];
        let w = want.min(pw * 0.3);
        let nl = px + w + gap;
        let k = (px + pw - nl) / pw;
        for c in g.cells.iter_mut().filter(|c| c[1] == sy && c[2] > 0.0) {
            *c = [nl + (c[0] - px) * k, c[1], c[2] * k, c[3]];
        }
        if g.strip == g.panels[row] {
            g.strip = [nl, py, pw * k, ph];
        }
        g.panels[row] = [nl, py, pw * k, ph];
        [px, py, w, ph]
    } else {
        let w = want.min(sw * 0.4);
        g.start = [sx + w + gap, sy, sw - w - gap, sh];
        [sx, sy, w, sh]
    }
}

/// M197: an unfinished match on offer: the host's Match picker; resuming, the locked settings dimmed, a dropped player's
/// card held for them ("Waiting for …", how to take it back). B933: nothing by the title tab or on the cards back in
/// their seats: the score shows on the Match picker and the Resume button.
fn resume(d: &mut Draw, m: &Menu, r: &Room, g: &frame::Geo, on: &dyn Fn(Item) -> bool, hit: &dyn Fn(&mut Draw, Item, [f32; 4], Press)) {
    let Some(res) = r.resume.as_ref() else { return };
    let lobby = m.screen == Screen::Lobby;
    if m.net.hosting {
        let rect = m.lobby_match();
        let value = if res.on { format!("Resume {}", res.score) } else { "New match".into() };
        let mut mg = g.clone();
        (mg.panels, mg.cells) = (vec![rect], [rect; 6]);
        frame::strip(d, m, &mg, &[Cell { label: "MATCH", value, arrows: true, sel: on(Item::Button("Match")), thumb: Thumb::None }]);
        hit(d, Item::Button("Match"), rect, OK);
    }
    if !res.on {
        return;
    }
    // the save's settings, locked
    for (k, &cell) in g.cells.iter().enumerate() {
        if cell[2] > 0.0 && !g.cells[..k].contains(&cell) {
            let inner = [cell[0] + 2.0 * PX, cell[1] + 2.0 * PY, cell[2] - 4.0 * PX, cell[3] - 4.0 * PY];
            frame::rounded(d, inner, 10.0 * PX, frame::NAVY, 72.0);
        }
    }
    if !lobby {
        return;
    }
    let waiting = r.waiting();
    let s = g.k * g.s;
    for (i, &[x, y, w, h]) in g.plates.iter().enumerate() {
        if let Some((_, peer)) = waiting.iter().find(|(k, _)| *k == i) {
            // held for its player: dimmed, who it waits for and how they get it back
            let inset = 6.0 * s * roster::PX;
            frame::rounded(d, [x + inset, y + inset, w - 2.0 * inset, h - 2.0 * inset], 10.0 * s * roster::PX, frame::NAVY, 128.0);
            let (big, small) = (16.0 * s * roster::PY, 11.0 * s * roster::PY);
            let mid = y + h * 0.42;
            d.label(&format!("Waiting for {}", res.name(peer)), x + w / 2.0, mid - big, big, w - 16.0 * s * roster::PX, frame::GOLD);
            let how = if m.net.short.is_empty() { "Rejoining takes this seat back".to_string() } else { format!("Rejoining with code {} takes this seat back", m.net.short) };
            d.label(&how, x + w / 2.0, mid + 6.0 * s * roster::PY, small, w - 16.0 * s * roster::PX, WHITE);
        }
    }
}

/// B880: the legend's △, the online lobby's Swap team button (F81: the host's Mode is L3, `legend::MODE_GLYPH`) (□ is Remove there, as on every screen).
pub(in super::super) const LOBBY_MODE_GLYPH: u8 = 3;

/// The top bar's Mode / Swap team button's art (none: no button for this machine to press): its glyph (B880: the
/// lobby's △, □ being Remove there; the select's □) in `last`, the art of the device that last pressed (B921).
pub(in super::super) fn mode_glyph(m: &Menu, last: super::super::legend::Style) -> Option<(super::super::legend::Style, u8)> {
    let (lobby, guest) = (m.screen == Screen::Lobby, !m.net.hosting);
    // B906: a quick match still looking: 1P's □ (a tap) switches the mode it looks for
    let finding = !lobby && m.seats[0].is_some_and(|dev| m.quick_flips(dev));
    match guest {
        _ if finding => frame::page_glyph_in(m, Some(0), last).map(|s| (s, roster::MODE_GLYPH)),
        true => frame::page_glyph_in(m, if lobby { m.lobby_team() } else { (0..4).find(|&p| m.seats[p].is_some_and(|dev| m.online_team(dev).is_some())) }, last)
            .map(|s| (s, if lobby { LOBBY_MODE_GLYPH } else { roster::MODE_GLYPH })),
        // F81: the host's Mode button: L3 (keyboard: M) on both screens
        false => frame::page_glyph_in(m, (0..4).find(|&p| m.seats[p].is_some()), last).filter(|_| m.can_cycle()).map(|s| (s, super::super::legend::MODE_GLYPH)),
    }
}

/// F9: the mode pill of a Tournament lobby (F34: or a team-up one), drawn over Singles / Doubles: gold, its button's
/// glyph (`glyph`: style and glyph, as [`frame::bar_on`]) and the word.
fn tour_pill(d: &mut Draw, g: &frame::Geo, glyph: Option<(super::super::legend::Style, u8)>, sel: bool, word: &str) {
    let [mx, my, mw, mh] = g.mode;
    frame::ringed(d, g.mode, mh / 2.0, g.x(2.0), WHITE, Some(frame::GOLD));
    if sel {
        frame::focus(d, g.mode, mh / 2.0, g.x(3.0), g.x(3.0));
    }
    let gh = g.y(24.0);
    let lx = match glyph {
        Some((style, n)) => {
            let gw = gh * super::super::legend::glyph_aspect(style, n);
            d.q(super::super::Tex::Glyph(style, n), [0.0; 4], [mx + g.x(10.0), my + (mh - gh) / 2.0, gw, gh], WHITE, 128.0);
            mx + g.x(20.0) + gw
        }
        None => mx + g.x(16.0),
    };
    let ws = g.y(20.0);
    let w = mx + mw - g.x(16.0) - lx;
    d.label(word, lx + w / 2.0, my + (mh - ws) / 2.0, ws, w, frame::NAVY);
}

/// The top bar's buttons right of the title: Copy link (dim until there's a link), the host's Public / Private (a
/// browser's LAN lobby's Paste), the code pill (`online::corner`: CODE, the code greyed until it's live, the relay's
/// chip) and Singles / Doubles (a guest's Swap team: its △ in the lobby, B880, dimmed when it has no seat to move to).
fn top_bar(d: &mut Draw, m: &Menu, r: &Room, g: &frame::Geo, on: &dyn Fn(Item) -> bool, hit: &dyn Fn(&mut Draw, Item, [f32; 4], Press)) {
    let lobby = m.screen == Screen::Lobby;
    let guest = !m.net.hosting;
    let at = |it: Item| m.items().contains(&it);
    // Singles / Doubles: the host's □ (or a tap) switches; on the select a tap is the □ (B375, B392); a guest's tap is
    // its □ on either screen (Swap team)
    // B906: a quick match still looking: 1P's □ (a tap) switches the mode it looks for
    let finding = !lobby && m.seats[0].is_some_and(|dev| m.quick_flips(dev));
    // F81: the host's tap on the select is its L3 (the Mode menu)
    let tap: fn(&mut Press) = if lobby { |k: &mut Press| k.card = true } else if !guest && !finding { |k: &mut Press| k.mode = true } else { |k: &mut Press| k.page = true };
    let glyph = mode_glyph(m, super::super::legend::last_style());
    // B795: a singles lobby has no team to swap to: its guests see Singles there, as the host does
    frame::bar_on(d, g, "", r.doubles, guest && r.doubles && !finding, glyph, (guest || !lobby).then(|| super::super::pointer::press(tap)), on(Item::Mode));
    if let Some(word) = m.mode_word().filter(|_| (m.cup_lobby() || r.team != 0) && !(guest && m.lobby_team().is_some())) {
        tour_pill(d, g, glyph, on(Item::Mode), word);
    }
    if lobby && !guest {
        hit(d, Item::Mode, g.mode, OK);
    }
    if guest && lobby && m.lobby_team().is_none() {
        frame::rounded(d, g.mode, g.mode[3] / 2.0, frame::NAVY, 64.0);
    }
    // the code pill, right-aligned in its place
    let [cx, cy, cw, ch] = g.code;
    let left = super::corner(d, m, cx + cw, cy, ch, cx);
    if on(Item::Button("Code")) {
        frame::focus(d, [left, cy, cx + cw - left, ch], ch / 2.0, 3.0 * PX, 3.0 * PX);
    }
    hit(d, Item::Button("Code"), [left, cy, cx + cw - left, ch], OK);
    let dim = shared(&m.net).is_none() && !long_code(&m.net);
    let copy = if long_code(&m.net) { "Copy long code" } else { "Copy link" };
    let side = if m.lan_host() { (Item::Button("Paste"), "Paste", frame::BUTTON) } else { (Item::Button("Public"), if r.private { "Private" } else { "Public" }, if r.private { frame::BUTTON } else { frame::GREEN }) };
    // F132: each wears its icon: the link, a lock while Private, a globe while Public (Paste: the link too)
    let side_icon = if m.lan_host() { UiIcon::CopyLink } else if r.private { UiIcon::Lock } else { UiIcon::Globe };
    for (it, rect, words, fill, icon) in [(Item::Button("Copy Link"), g.copy, copy, frame::BUTTON, UiIcon::CopyLink), (side.0, g.public, side.1, side.2, side_icon)] {
        let [_, _, bw, bh] = rect;
        if bw <= 0.0 || !at(it) && !(it == Item::Button("Copy Link") && m.online()) {
            continue;
        }
        frame::ringed(d, rect, bh / 2.0, 2.0 * PX, WHITE, Some(fill));
        if on(it) {
            frame::focus(d, rect, bh / 2.0, 3.0 * PX, 3.0 * PX);
        }
        // B1098: the words grow with a phone's wider pill
        let size = 14.0 * PY * m.lobby_bar_scale();
        let rgb = if dim && it == Item::Button("Copy Link") { [70.0; 3] } else { WHITE };
        d.icon_label(icon, words, rect, size, 6.0 * PX, rgb);
        hit(d, it, rect, OK);
    }
    settings_pill(d, m);
}

/// B1007: on a touch screen the Settings pill left of Copy link, where the Settings key works.
fn settings_pill(d: &mut Draw, m: &Menu) {
    if m.settings_pill_shows() {
        settings_pill::draw(d, m.lobby_settings());
    }
}

/// B523: the host carrying a card: it stays dimmed where it was, "Moving"; the card it would go onto says what the
/// drop does.
fn carried(d: &mut Draw, m: &Menu, r: &Room, i: usize, rect: [f32; 4], s: f32) {
    let Some(from) = m.carrying() else { return };
    let words = match m.target_seat() {
        _ if i == from => "Moving",
        Some(t) if t == i && !r.can_swap(from, i) => "Can't swap",
        Some(t) if t == i && r.seats.get(i).is_some_and(Option::is_none) => "Move here",
        Some(t) if t == i => "Swap",
        _ => return,
    };
    let [x, y, w, h] = rect;
    if i == from {
        frame::rounded(d, rect, 14.0 * s * roster::PX, frame::NAVY, 56.0);
    }
    let size = 16.0 * s * roster::PY;
    let (pw, ph) = ((d.width(words, size) + 28.0 * s * roster::PX).min(w - 8.0), size + 12.0 * s * roster::PY);
    let (px, py) = (x + (w - pw) / 2.0, y + h * 0.42 - ph / 2.0);
    frame::rounded(d, [px, py, pw, ph], ph / 2.0, if i == from { frame::NAVY } else { frame::GOLD }, 128.0);
    d.label(words, x + w / 2.0, py + (ph - size) / 2.0, size, pw - 8.0, if i == from { frame::GOLD } else { frame::NAVY });
}

/// The strip: Court, Umpire, Sets, Games, Mods, Markers (the host's ‹ › on the values that step). The host's own choices before
/// the lobby is open; a guest's "..." until its line-up comes.
fn strip(d: &mut Draw, m: &Menu, r: Option<&Room>, g: &frame::Geo, on: &dyn Fn(Item) -> bool, hit: &dyn Fn(&mut Draw, Item, [f32; 4], Press)) {
    let text = d.text;
    let host = m.net.hosting;
    let own = (r.is_none() && host).then(|| m.room());
    let Some(r) = r.or(own.as_ref()) else {
        let cell = |label| Cell { label, value: "...".into(), arrows: false, sel: false, thumb: Thumb::None };
        return frame::strip(d, m, g, &[cell("COURT"), cell("UMPIRE"), cell("SETS"), cell("GAMES"), cell("MODS"), cell("MARKERS")]);
    };
    // the host's own choice (Random stays Random), a guest's the lobby's
    // M197: resuming, the save's (in the room) and fixed
    let (host, steps) = (host && !r.resuming(), host && !r.resuming());
    let (court, sets, games, umpire) = if host { (m.court, m.sets, m.games, m.umpire as usize) } else { (m.room_court_value(r), r.sets, r.games, r.umpire as usize) };
    let umpire_name = match r.umpire_mod.as_ref().filter(|_| !host && !r.vanilla) {
        // M8f3: the host's umpire mod by its name (a guest without it hears the donor)
        Some((_, name)) => name.clone(),
        None => m.umpire_name(text, umpire),
    };
    let cells = [
        Cell { label: "COURT", value: m.room_court_name(text, r, host), arrows: false, sel: on(Item::Set(0)), thumb: Thumb::Court(court) },
        Cell { label: "UMPIRE", value: umpire_name, arrows: false, sel: on(Item::Set(1)), thumb: Thumb::Umpire(umpire) },
        Cell { label: "SETS", value: super::super::SETS.get(sets).copied().unwrap_or(1).to_string(), arrows: steps, sel: on(Item::Set(2)), thumb: Thumb::None },
        Cell { label: "GAMES", value: games.to_string(), arrows: steps, sel: on(Item::Set(3)), thumb: Thumb::None },
        Cell { label: "MODS", value: if r.vanilla { "None" } else { "Allowed" }.to_string(), arrows: steps, sel: on(Item::Set(4)), thumb: Thumb::None },
        Cell { label: "MARKERS", value: if r.no_marks { "Off" } else { "On" }.to_string(), arrows: steps, sel: on(Item::Set(5)), thumb: Thumb::None },
    ];
    frame::strip(d, m, g, &cells);
    for (i, cell) in g.cells.iter().enumerate() {
        let [x, y, w, h] = *cell;
        hit(d, Item::Set(i), *cell, OK);
        if i >= 2 {
            // a tap on the ‹ › halves: back or on
            hit(d, Item::Set(i), [x, y, w * 0.35, h], Press { ok: true, left: true, ..default() });
            hit(d, Item::Set(i), [x + w * 0.65, y, w * 0.35, h], Press { ok: true, right: true, ..default() });
        }
    }
}

/// The Start button's small line: "n of N ready", then who is still picking, else the mod `fetching` the match waits
/// for, else the seats a lobby opened to online has, else the computer players filling open seats.
pub(in super::super) fn ready_line(m: &Menu, r: &Room, fetching: Option<&str>) -> String {
    let (n, of) = ready_count(r);
    let picking = (0..r.seats.len()).find(|&i| state(r, i) == State::Picking).and_then(|i| r.seats[i].as_ref().map(|s| super::seat_name(m, r, i, &s.peer)));
    match (&picking, super::team_cards::open_shown(r)) {
        (Some(p), _) => format!("{n} of {of} ready · {p} is still picking"),
        (None, _) if let Some(f) = fetching => format!("{n} of {of} ready · downloading a mod: {f}"),
        // B838: a Gauntlet run opened to online: one seat for a buddy, then full
        (None, _) if let Some(w) = super::open::gauntlet_seats_word(r) => format!("{n} of {of} ready · {w}"),
        (None, 0) if n == of => "Everyone ready".to_string(),
        (None, 0) => format!("{n} of {of} ready"),
        (None, open) => format!("{n} of {of} ready · +{open} COM"),
    }
}

/// The host's Start ("n of N ready · who is still picking") or a guest's Ready / Not ready; before the lobby is open,
/// what it waits for (no tap).
fn start_button(d: &mut Draw, m: &Menu, r: Option<&Room>, g: &frame::Geo, items: &[Item], on: &dyn Fn(Item) -> bool) {
    let big = if m.net.hosting { "Start" } else { "Ready" };
    let Some(r) = r else {
        let small = if m.net.hosting { "Opening the lobby..." } else { "Joining the lobby..." };
        return frame::start(d, g, big, small, false, false);
    };
    let Some(k) = items.iter().position(|it| matches!(it, Item::Button("Start" | "Ready"))) else { return };
    let (n, of) = ready_count(r);
    // M122: a player whose mods' looks are still downloading (the match waits for them)
    let fetching = super::downloading(m, r);
    let ready = ready_line(m, r, fetching.as_deref());
    let (big, small, play) = match items[k] {
        _ if m.counting() > 0 => (format!("Cancel ({})", m.counting()), "The match is starting".to_string(), false),
        // M161: the start waits for the downloads (then counts down by itself), or for a choice about a mod
        _ if m.held() && let Some(f) = &fetching => ("Downloading...".into(), format!("Starts once everyone has it: {f}"), false),
        _ if m.held() => ("Cancel".into(), "The match is starting".to_string(), false),
        // M197: a resume waits for every player of the saved match back in their seat
        Item::Button("Start") if r.resuming() => {
            let (back, all) = r.back_of();
            match (r.waiting().first(), r.resume.as_ref()) {
                (Some((_, p)), Some(res)) => ("Resume".into(), format!("{back} of {all} back · waiting for {}", res.name(p)), false),
                _ => ("Resume".into(), format!("{all} of {all} back"), true),
            }
        }
        Item::Button("Start") if fetching.is_some() => ("Downloading...".into(), ready, false),
        Item::Button("Start") => ("Start".into(), ready, true),
        _ if m.net.prepared && fetching.is_some() => ("Not ready".into(), ready, false),
        _ if m.net.prepared => ("Not ready".into(), format!("{n} of {of} ready · waiting for the host"), false),
        _ if fetching.is_some() => ("Ready".into(), ready, false),
        _ => ("Ready".into(), format!("{n} of {of} ready · waiting for the host"), false),
    };
    // M197: the unfinished match's score (B933: here, not by the title; the host's Match picker shows it already)
    let small = match r.resume.as_ref() {
        Some(res) if res.on && !m.net.hosting => format!("{} · {small}", res.score),
        _ => small,
    };
    frame::start(d, g, &big, &small, play, on(items[k]));
    if m.screen == Screen::Lobby {
        d.hit(g.start, Act::Row(k, OK));
    }
}

#[cfg(test)]
#[path = "lobby_phone_tests.rs"]
mod phone_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::{CPU, Live, Pick, Seat};

    fn room() -> Room {
        let seat = |peer: &str, c| Some(Seat { peer: peer.into(), pick: Pick::disc(c, 0) });
        Room { doubles: true, seats: vec![seat("host", 6), seat("g", 1), seat(CPU, 9), None], ..Default::default() }
    }

    #[test]
    fn seat_states_and_ready_count() {
        let mut r = room();
        assert_eq!((0..4).map(|i| state(&r, i)).collect::<Vec<_>>(), [State::Ready, State::Waiting, State::Ready, State::Open]);
        r.picking.insert("g".into());
        assert_eq!(state(&r, 1), State::Picking);
        r.picking.clear();
        // the live place still choosing is picking, even out of `picking`
        r.live.insert("g".into(), vec![Live { char: 4, ..Default::default() }]);
        assert_eq!(state(&r, 1), State::Picking);
        r.live.insert("g".into(), vec![Live { char: 4, ready: true, ..Default::default() }]);
        r.ready.insert("g".into());
        assert_eq!(state(&r, 1), State::Ready);
        assert_eq!(ready_count(&r), (3, 4));
    }

    /// Any aspect ratio: every item inside the view, apart, the columns over the strip.
    #[test]
    fn lays_out_at_any_aspect() {
        for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 1.0, 3.0 / 4.0, 9.0 / 16.0, 0.4] {
            for (hosting, resume) in [(true, false), (false, false), (true, true), (false, true)] {
                let mut m = Menu { screen: super::super::super::Screen::Lobby, grid: super::super::super::Grid::fit(aspect), ..default() };
                super::super::sample(&mut m);
                m.net.hosting = hosting;
                // M197: an unfinished match on offer: the host's Match picker leads the bottom bar
                if resume {
                    let r = m.net.room.as_mut().unwrap();
                    r.resume = Some(crate::net::Resume { chip: "3-5 · 40-40 · MAYA to serve".into(), score: "3-5".into(), on: true, saved: Box::new(r.clone()) });
                    assert_eq!(m.items().contains(&Item::Button("Match")), hosting);
                }
                let g = m.lobby_geo();
                // M121: the lobby is the select's columns, across the whole view
                let [l, t, r, b] = m.grid.view;
                let inside = |c: &[f32; 4]| c[0] >= l - 0.01 && c[1] >= t - 0.01 && c[0] + c[2] <= r + 0.01 && c[1] + c[3] <= b + 0.01;
                let apart = |a: &[f32; 4], c: &[f32; 4]| a[0] + a[2] <= c[0] + 0.01 || c[0] + c[2] <= a[0] + 0.01 || a[1] + a[3] <= c[1] + 0.01 || c[1] + c[3] <= a[1] + 0.01;
                let items = m.items();
                let rects = m.lobby_rects();
                for (k, a) in rects.iter().enumerate() {
                    assert!(inside(a), "{aspect} {:?} {a:?}", items[k]);
                    for (j, c) in rects.iter().enumerate().skip(k + 1) {
                        assert!(apart(a, c), "{aspect}: {:?} {a:?} over {:?} {c:?}", items[k], items[j]);
                    }
                }
                // the columns over the strip, inside the stage
                assert!(g.plates.iter().all(|p| p[0] >= g.court[0] - 0.01 && p[0] + p[2] <= g.court[0] + g.court[2] + 0.01 && p[1] + p[3] <= g.strip[1] + 0.01), "{aspect} {:?} {:?}", g.plates, g.strip);
            }
        }
    }

    /// B936b: on a phone on its side with the touch pad (19.5:9 and 16:9), the top bar's buttons sit under the pad's
    /// shoulder row, Start ends left of its face buttons, and a popup (the Team up menu's six rows) clears the header,
    /// at Menu Size 100 % and bigger.
    #[test]
    fn clear_of_the_touch_pad() {
        // an iPhone on its side (notch and home bar insets) and a plain window, each at 19.5:9 and 16:9
        let phones = [(874.0, 402.0, [62.0, 0.0, 62.0, 21.0]), (874.0, 402.0, [0.0; 4]), (1280.0, 720.0, [0.0; 4]), (1280.0, 720.0, [48.0, 0.0, 48.0, 20.0])];
        for (size, safe, k) in phones.into_iter().flat_map(|(w, h, safe)| [1.0, 1.25].map(|k| (bevy::math::Vec2::new(w, h), safe, k))) {
            for hosting in [true, false] {
                let mut m = Menu { screen: super::super::super::Screen::Lobby, grid: super::super::super::safe_reach::touch_grid(size, safe, k), ..default() };
                super::super::sample(&mut m);
                m.net.hosting = hosting;
                let (row, face) = (m.grid.reach.row.unwrap(), m.grid.reach.face_left.unwrap());
                let g = m.lobby_geo();
                let mut head = 0.0f32;
                for b in [g.code, g.copy, g.public, g.mode].into_iter().filter(|b| b[2] > 0.0) {
                    assert!(b[1] >= row, "{size} {safe:?} {k} hosting {hosting}: top bar button {b:?} under the shoulder row (to {row})");
                    head = head.max(b[1] + b[3]);
                }
                assert!(g.start[0] + g.start[2] <= face, "{size}: Start {:?} under the face buttons (from {face})", g.start);
                let p = super::super::popup_box(6, m.popup_room());
                assert!(p[1] >= head, "{size}: popup {p:?} into the header (to {head})");
                assert!(p[1] + p[3] <= m.grid.view[3] + 0.01, "{size}: popup {p:?} past the view {:?}", m.grid.view);
            }
        }
    }
}
