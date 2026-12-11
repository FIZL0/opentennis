//! B975a: the online lobby's rows area (the seats' cards over the strip, Leave and Start) scrolls where it doesn't fit.
//! The lobby's size comes from the window alone (B975, `lobby_scale`), which leaves out what can still come over the
//! cards: the relay's notice band, a doubles cup's team line, the touch pad lane at its floor. With one of them up, the
//! cards would lose their row of tiles; instead the area is laid out as tall as the cards need (every card keeps its
//! row of tiles, the rows under them as ever) and scrolled under the header, cut at the header's foot and the legend's
//! top. It follows the cursor: on the lobby the chosen card, setting or button, on the select this machine's player's
//! card, moved just enough to show it (so the wheel and a finger's drag, which step the cursor, scroll it too). A thin
//! scroll bar right of the cards says where it is.

use super::super::super::{Draw, Menu, Screen, look, roster};
use super::{Item, frame};
use roster::{MARGIN, PX, PY};

/// How the rows area is laid out: `extra` taller than the view leaves it (0: it fits), scrolled `off` up (menu units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::play::main_menu) struct Rows {
    pub extra: f32,
    pub off: f32,
}

/// The room kept between the followed card or row and the area's top and bottom (mockup px).
const EDGE: f32 = 12.0;

/// B1100: the least height an empty seat's box keeps (mockup px): its seat number and two lines of words
/// ("Waiting for a player" wrapped) at full size, with the gaps and padding round them (`roster::card`'s open seat).
pub(in crate::play::main_menu) const EMPTY_MIN: f32 = 2.0 * 6.0 + 2.0 * 8.0 + 17.0 + 17.0 * 2.3;

impl Menu {
    /// The online lobby's rows area as drawn: as tall as the cards need to keep a row of tiles, scrolled where the
    /// cursor took it (`lobby_top`, held inside the area). Off the lobby's pages, or where it fits, as laid out.
    pub(in crate::play::main_menu) fn lobby_rows(&self) -> Rows {
        if !super::scale::uses(self) {
            return Rows::default();
        }
        let c = self.columns_at(Rows::default());
        // B1080: nobody on any seat yet: the empty seats' boxes shrink to the room left, so the setup under them fits;
        // B1100: scrolled only where they'd shrink under their least height
        let short = if self.lobby_seats_empty() { empty_short(&c) } else { c.short() };
        if short <= 0.0 {
            return Rows::default();
        }
        // (a hair over, so the cards are whole past rounding)
        let extra = short + 0.01 * PY;
        Rows { extra, off: self.lobby_top.clamp(0.0, extra) }
    }

    /// The rows area's top and bottom on screen: the cards' top unscrolled (under the top bar, the notice band and a
    /// team line) to the view's foot (the legend's top).
    pub(in crate::play::main_menu) fn lobby_area(&self) -> [f32; 2] {
        let c = self.columns_at(Rows::default());
        [c.parts(0).card[1], self.grid.view[3]]
    }

    /// What the rows area keeps on view, as drawn: on the lobby the chosen seat's card, setting or bottom-row button
    /// (none for the top bar's), a card down to its tiles; on the select this machine's first player's card, alike.
    fn lobby_followed(&self) -> Option<[f32; 4]> {
        match self.screen {
            Screen::Lobby => {
                let item = *self.items().get(self.sel)?;
                match item {
                    Item::Mode | Item::Button("Code" | "Copy Link" | "Public" | "Paste") => None,
                    Item::Seat(p) => Some(self.lobby_card_view(p)),
                    _ => self.lobby_rects_geo().get(self.sel).copied(),
                }
            }
            _ => (0..self.columns().n).find(|&p| !self.compact(p)).map(|p| self.lobby_card_view(p)),
        }
    }

    /// B1080: every seat's card is an empty one (this machine's held open, "Press ✕ to join", or one waiting for a
    /// player): no card has tiles to keep on view.
    fn lobby_seats_empty(&self) -> bool {
        let Some(room) = self.net.room.as_ref() else { return false };
        let n = self.columns_at(Rows::default()).n;
        let taken = |p: usize| room.seats.get(p).is_some_and(Option::is_some);
        (0..n).all(|p| self.seats[p] == Some(super::super::super::Dev::Open) || self.seats[p].is_none() && !taken(p) && self.net.edit != Some(p))
    }

    /// Seat `p`'s card down to its row of tiles (what the rows area keeps on view of it), as drawn.
    pub(in crate::play::main_menu) fn lobby_card_view(&self, p: usize) -> [f32; 4] {
        let parts = self.columns().parts(p);
        let [x, y, w, _] = parts.card;
        [x, y, w, parts.grid[1] + parts.grid[3] - y]
    }
}

/// B1100: how much taller the view would have to be for every empty seat's box to keep [`EMPTY_MIN`]: 0 where they
/// do; twice a box's shortfall with the boxes in two rows of two.
fn empty_short(c: &roster::Columns) -> f32 {
    let card = c.parts(0).card;
    let stacked = c.n >= 3 && c.parts(2).card[1] > card[1];
    (EMPTY_MIN * PY - card[3]).max(0.0) * if stacked { 2.0 } else { 1.0 }
}

/// Moves the foot's rects (`Menu::lobby_foot_at`) `off` up.
pub(in crate::play::main_menu) fn shift(g: &mut frame::Geo, off: f32) {
    if off == 0.0 {
        return;
    }
    for r in [&mut g.stage, &mut g.court, &mut g.strip, &mut g.back, &mut g.start].into_iter().chain(g.cells.iter_mut()).chain(g.panels.iter_mut()) {
        r[1] -= off;
    }
}

/// Scrolls the rows area just enough to show what it follows (`Menu::lobby_followed`; the top of it if it's taller
/// than the area), and back to the top where it fits. Whether it moved.
pub(in crate::play::main_menu) fn follow(m: &mut Menu) -> bool {
    // B1113: where a finger's drag left it, until the cursor moves
    if super::super::super::pointer::pull::lobby_held(m) {
        return false;
    }
    let rows = m.lobby_rows();
    let to = match (rows.extra > 0.0).then(|| m.lobby_followed()).flatten() {
        Some([_, y, _, h]) => {
            let [top, bottom] = m.lobby_area();
            let e = EDGE * PY;
            // where it sits unscrolled, and the offsets that show it whole
            let y0 = y + rows.off;
            let (lo, hi) = (y0 + h - (bottom - e), y0 - (top + e));
            rows.off.max(lo).min(hi).clamp(0.0, rows.extra)
        }
        None => rows.off,
    };
    let moved = (to - m.lobby_top).abs() > 1e-4;
    if moved {
        m.lobby_top = to;
    }
    moved
}

/// Where the quads and taps drawn from here on start, for [`clip`].
pub(in crate::play::main_menu) fn mark(d: &Draw) -> (usize, usize) {
    (d.out.len(), d.hits.len())
}

/// Cuts what was drawn since `from` ([`mark`]) to the rows area where it scrolls: quads (pictures and words cut
/// alike, those wholly outside dropped) and taps, so nothing scrolled under the header or the legend shows or takes a
/// tap. Draws the scroll bar right of the cards.
pub(in crate::play::main_menu) fn clip(d: &mut Draw, m: &Menu, (q, h): (usize, usize)) {
    let rows = m.lobby_rows();
    if rows.extra <= 0.0 {
        return;
    }
    let [top, bottom] = m.lobby_area();
    let mut k = q;
    while k < d.out.len() {
        let quad = &mut d.out[k];
        let [x, y, w, hh] = quad.dst;
        let (y1, y2) = (y.max(top), (y + hh).min(bottom));
        if y2 <= y1 {
            d.out.remove(k);
            continue;
        }
        if (y1, y2) != (y, y + hh) {
            let [sx, sy, sw, sh] = quad.src;
            let f = sh / hh;
            quad.src = [sx, sy + (y1 - y) * f, sw, (y2 - y1) * f];
            quad.dst = [x, y1, w, y2 - y1];
            // the corners on a cut edge square
            if y1 > y {
                quad.round[0] = 0.0;
                quad.round[1] = 0.0;
            }
            if y2 < y + hh {
                quad.round[2] = 0.0;
                quad.round[3] = 0.0;
            }
        }
        k += 1;
    }
    let mut k = h;
    while k < d.hits.len() {
        let [x, y, w, hh] = d.hits[k].rect;
        let (y1, y2) = (y.max(top), (y + hh).min(bottom));
        if y2 <= y1 {
            d.hits.remove(k);
            continue;
        }
        d.hits[k].rect = [x, y1, w, y2 - y1];
        k += 1;
    }
}

/// The scroll bar in the margin right of the cards: its thumb the share of the area on view, where it's scrolled to.
pub(in crate::play::main_menu) fn bar(d: &mut Draw, m: &Menu) {
    let rows = m.lobby_rows();
    if rows.extra <= 0.0 {
        return;
    }
    let [top, bottom] = m.lobby_area();
    let x = m.lobby_sides()[1] + (MARGIN * PX - look::BAR * PX) / 2.0;
    let e = EDGE * PY;
    let shown = bottom - top;
    // (in tenths of a unit: the bar counts whole steps)
    let n = |v: f32| (v * 10.0).round() as usize;
    look::scroll_bar(d, [x, top + e, look::BAR * PX, shown - 2.0 * e], look::c(look::BLUE), n(shown), n(shown + rows.extra), n(rows.off), n(rows.extra));
}

#[cfg(test)]
#[path = "lobby_scroll_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "lobby_empty_tests.rs"]
mod empty_tests;
