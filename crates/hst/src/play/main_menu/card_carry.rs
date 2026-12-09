//! F124: a tap, a click or ✕ on a player card opens that player's character pick; moving cards is by drag only
//! (mouse or touch, `assign_drag.rs`). What follows is the carry the drag drives.
//!
//! F31: 1P moves players between slots on the local Ready to play? screen, as on the controllers screen. ✕ on a
//! player card picks it up (it lifts off, its slot left a dashed outline), the arrows carry it over the other slots
//! (the one it would swap with rings gold), ✕ drops it there: the two players trade slots, picks, handicaps and
//! controllers with them (humans and computer players, either team). ○ puts it back; ✕ on its own slot picks that
//! card again, as before. The look and the "1P's slot never left without a controller" rule are the controllers
//! screen's (`assign_drag.rs`). F31b: the same on the local character select while players still pick: 1P's ↑ above
//! its grid goes up onto the player cards (`Menu::card_hover`, `menu_chars_step.rs`).

use super::{CONFIRM_ROWS, Dev, Draw, Effect, Menu, Press, Quad, Screen};

impl Menu {
    /// Whether the player cards can be carried here: the local Ready to play? screen or character select (F31b) of
    /// a free match or a cup's (F90; a Challenge's slots are fixed).
    pub(super) fn carries_cards(&self) -> bool {
        matches!(self.screen, Screen::Confirm | Screen::Chars) && !self.online() && self.contest.is_none() && self.picking.is_none()
    }

    /// Whether trading seats `p` and `q` would leave 1P's seat without a controller (the controllers screen's rule).
    pub(super) fn empties_1p(&self, p: usize, q: usize) -> bool {
        // F90: on a cup's select the cards keep their entrants and whoever is seated drives: any move goes
        if self.tour_lead().is_some() {
            return false;
        }
        let f = self.first_seat();
        q == f && self.seats[p].is_none() || p == f && self.seats[q].is_none()
    }

    /// Whether a carried card from slot `p` may be dropped on slot `q`: another slot, 1P's still with a controller,
    /// and something to trade (two computer players trade their picks).
    pub(super) fn card_swaps(&self, p: usize, q: usize) -> bool {
        let n = self.players();
        let differ = self.seats[p] != self.seats[q] || self.bots[p] != self.bots[q] || self.players[p] != self.players[q];
        self.carries_cards() && p != q && p < n && q < n && !self.empties_1p(p, q) && differ
    }

    /// Whether 1P's ✕ picks up slot `p`'s card: there's a slot it can go to.
    pub(super) fn card_carriable(&self, p: usize) -> bool {
        (0..self.players()).any(|q| self.card_swaps(p, q))
    }

    /// The slot the carried card hovers over (the focused plate; on the select the card 1P's cursor is on).
    pub(super) fn carry_over(&self) -> Option<usize> {
        let over = if self.screen == Screen::Chars { self.card_hover } else { self.sel.checked_sub(CONFIRM_ROWS) };
        self.carry.and(over.filter(|&q| q < self.players()))
    }

    /// F31b: whether `dev` works the select's player cards: 1P's device on the local select, no name picker open.
    pub(super) fn select_cards(&self, dev: Dev) -> bool {
        self.screen == Screen::Chars && self.carries_cards() && self.lead() == Some(dev) && !(0..self.players()).any(|q| self.naming(q))
    }

    /// F31b: whether 1P's ↑ goes up onto the player cards: the cursor it moves on its grid's top row (or its pick in,
    /// where ↑ did nothing), and some card there could move.
    pub(super) fn up_to_cards(&self, dev: Dev) -> bool {
        let Some(p) = self.driven(dev).filter(|_| self.select_cards(dev) && self.card_hover.is_none()) else { return false };
        // B828a: or an open card takes a computer player
        // F124: or a card whose pick in it could open again
        if !(0..self.players()).any(|q| self.card_carriable(q) || self.add_com_slot(q) || self.tour_card_toggles(q) || self.card_repicks(dev, q) && self.players[q].ready) {
            return false;
        }
        let secs = self.sections();
        let cols = self.columns().cols.max(1);
        self.players[p].ready || self.grid_place(p, &secs).and_then(|at| super::tabs::unflat(&secs, at)).is_some_and(|(s, i)| s == 0 && i < cols)
    }

    /// F31b: the select's player cards, where the arrows go between them.
    pub(super) fn card_rects(&self) -> Vec<[f32; 4]> {
        let c = self.columns();
        (0..self.players()).map(|q| c.parts(q).card).collect()
    }

    /// Slots `p` and `q` trade players: their controllers, computer players, picks (handicaps with them), grid
    /// scrolls and COM cursors. A new device on 1P's slot drives the menus from here.
    pub(super) fn swap_players(&mut self, p: usize, q: usize) {
        self.seats.swap(p, q);
        self.bots.swap(p, q);
        self.players.swap(p, q);
        self.scroll.swap(p, q);
        self.followed.swap(p, q);
        // B901: a computer player's open pick (its grid cursor and the person picking for it) goes with its card
        self.swap_com_cursors(p, q);
        if let Some(d @ (Dev::Keys | Dev::Pad(_))) = self.seats[self.first_seat()] {
            self.p1 = Some(d);
        }
    }

    /// B902: the first open card (one that takes a computer player) after slot `p` in slot order, wrapping round.
    pub(super) fn open_card_after(&self, p: usize) -> Option<usize> {
        let n = self.players();
        (1..=n).map(|i| (p + i) % n).find(|&q| self.add_com_slot(q))
    }

    /// A press on the Ready to play? screen while a card is carried (`true`: taken). Only 1P's device and the keyboard
    /// carry; ✕ on the carried card's own slot falls through (that card picked again).
    pub(super) fn card_carry_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if !self.carries_cards() || self.carry.is_some_and(|p| p >= self.players()) {
            self.carry = None;
            return false;
        }
        if !(self.lead() == Some(dev) || dev == Dev::Keys) {
            // another device that tapped the strip waits while 1P carries a card
            return self.carry.is_some();
        }
        // F124: ✕ on a plate never picks it up (a drag moves cards): it falls through to that card picked again
        let Some(from) = self.carry else { return false };
        let over = self.carry_over().unwrap_or(from);
        if k.ok && over == from {
            // put down where it was: the old ✕ on a plate (that card picked again) runs next
            self.carry = None;
            return false;
        }
        if k.ok && self.card_swaps(from, over) {
            self.swap_players(from, over);
            self.carry = None;
            out.push(Effect::Sound(1));
        } else if k.ok {
            out.push(Effect::Sound(1));
        } else if k.back {
            self.carry = None;
            self.sel = CONFIRM_ROWS + from;
            out.push(Effect::Sound(1));
        } else if k.up || k.down || k.left || k.right {
            // the arrows go about the slots only, as they lie
            let to = super::online::pill_step(&self.confirm_geo().plates, over, k);
            if to != over {
                self.sel = CONFIRM_ROWS + to;
                out.push(Effect::Sound(0));
            }
        }
        true
    }
}

/// Whether slot `p`'s card is the carried one, lifted off its column.
pub(super) fn lifted(m: &Menu, p: usize) -> bool {
    m.carries_cards() && m.carry == Some(p) && p < m.players()
}

/// The carried card's column quads from `start` on, lifted most of the way over the slot it hovers (and up), its own
/// slot left a dashed outline; returned to draw last ([`over`]).
pub(super) fn lift(d: &mut Draw, m: &Menu, p: usize, start: usize) -> Vec<Quad> {
    let c = m.columns();
    let (a, b) = (c.parts(p).card, c.parts(m.carry_over().unwrap_or(p)).card);
    let quads: Vec<Quad> = d.out.drain(start..).collect();
    // most of the way over, so the player it would swap with still shows beside it
    let up = 18.0 * super::roster::PY;
    let off = super::assign_drag::held_by_pointer(m, p).unwrap_or([(b[0] - a[0]) * 0.75, (b[1] - a[1]) * 0.75 - up]);
    super::assign_drag::lift_by(d, p, a, quads, off)
}

/// F31b: the select's player card 1P's cursor is up on (none carried) rings white, as a focused plate does.
pub(super) fn hover_ring(d: &mut Draw, m: &Menu) {
    let Some(q) = m.card_hover.filter(|&q| m.carry.is_none() && m.screen == Screen::Chars && m.carries_cards() && q < m.players()) else { return };
    use super::roster::PX;
    super::frame::focus(d, m.columns().parts(q).card, 14.0 * PX, 4.0 * PX, 3.0 * PX);
}

/// The slot the carried card would swap with rings gold, then the card itself over everything.
pub(super) fn over(d: &mut Draw, m: &Menu, lifted: Vec<Quad>) {
    if let (Some(p), Some(q)) = (m.carry, m.carry_over())
        && m.card_swaps(p, q)
    {
        super::assign_drag::gold_ring(d, m.columns().parts(q).card);
    }
    d.out.extend(lifted);
}

/// `HST_MENU=confirm-carry` (for `--shot`s): the local doubles Ready to play? screen, everyone ready, 1P (the
/// keyboard) carrying 3P's computer player over 2P's slot.
pub(super) fn demo(m: &mut Menu) {
    select_demo(m);
    if std::env::var("HST_MENU").as_deref() != Ok("confirm-carry") {
        return;
    }
    m.screen = Screen::Confirm;
    m.doubles = true;
    m.seats = [Some(Dev::Keys), None, None, None];
    m.bots = [false, true, true, false];
    for (p, pl) in m.players.iter_mut().enumerate() {
        (pl.cursor, pl.ready) = (p * 3 + 1, true);
    }
    (m.carry, m.sel) = (Some(2), CONFIRM_ROWS + 1);
}

/// F31b: `HST_MENU=select-carry` (for `--shot`s): the local doubles character select, 1P (the keyboard) still picking,
/// carrying 4P's computer player (ready) over 2P's slot.
fn select_demo(m: &mut Menu) {
    if std::env::var("HST_MENU").as_deref() != Ok("select-carry") {
        return;
    }
    m.screen = Screen::Chars;
    m.doubles = true;
    m.seats = [Some(Dev::Keys), None, None, None];
    m.bots = [false, true, true, true];
    for (p, pl) in m.players.iter_mut().enumerate() {
        (pl.cursor, pl.random, pl.ready) = (p * 3 + 1, false, p == 3);
    }
    (m.carry, m.card_hover) = (Some(3), Some(1));
}

/// F124: a player card's ✕ or tap opens that player's character pick; the pointer drags cards between slots on the
/// local character select as on the Ready to play? screen.
impl Menu {
    /// Whether 1P's `dev` ✕ on the select's slot `p` card opens a pick: its own card or a computer player's (an open
    /// card adds one instead), not another person's, who picks for themselves.
    pub(super) fn card_repicks(&self, dev: Dev, p: usize) -> bool {
        p < self.players() && (self.seats[p] == Some(dev) || self.bot(p) && !self.add_com_slot(p))
    }

    /// 1P's `dev` ✕ or tap on the select's slot `p` card: that player picks again, 1P's cursor down off the cards on
    /// their pick (a computer player's opens for 1P). Another person's card buzzes; a pick already open is left as it is.
    pub(super) fn card_repick(&mut self, dev: Dev, p: usize, out: &mut Vec<Effect>) {
        if !self.card_repicks(dev, p) {
            out.push(Effect::Sound(1));
            return;
        }
        self.card_hover = None;
        if self.driven(dev) == Some(p) && !self.players[p].ready {
            return;
        }
        self.unready(p);
        if self.com_added(p) {
            self.com_cursor.by[p] = Some(dev);
        }
        out.push(Effect::Sound(1));
    }

    /// The slot a pointer press on `act` would lift if it drags: the controllers screen's and Ready to play? screen's
    /// rows ([`Menu::lifts`]), or on the local character select a player card 1P's carry could move.
    pub(in crate::play) fn lifts_at(&self, act: super::pointer::Act) -> Option<usize> {
        match act {
            super::pointer::Act::Row(r, _) => self.lifts(r),
            super::pointer::Act::Grid(p) if self.screen == Screen::Chars && (self.carry.is_none() || self.drag.is_some()) => {
                Some(p).filter(|&p| self.lead().is_some_and(|l| self.select_cards(l)) && self.card_carriable(p))
            }
            _ => None,
        }
    }

    /// The select's slot a player card from `p` let go at `at` swaps with, if any.
    fn select_target(&self, p: usize, at: [f32; 2]) -> Option<usize> {
        let inside = |[x, y, w, h]: [f32; 4]| (x..=x + w).contains(&at[0]) && (y..=y + h).contains(&at[1]);
        self.card_rects().into_iter().position(inside).filter(|&q| self.card_swaps(p, q))
    }

    /// The pointer carries the select's slot `p` card, grabbed at `grab`, to `at`: lifted, the card under the pointer
    /// it can swap with ringed gold.
    pub(super) fn carry_select(&mut self, p: usize, grab: [f32; 2], at: [f32; 2], out: &mut Vec<Effect>) {
        if self.lifts_at(super::pointer::Act::Grid(p)).is_none() || self.carry.is_some_and(|c| c != p) {
            if self.drag.take().is_some_and(|d| d.from == p) && self.carry == Some(p) {
                (self.carry, self.card_hover) = (None, None);
            }
            return;
        }
        if self.drag.is_none_or(|d| d.from != p) {
            out.push(Effect::Sound(2));
        }
        self.carry = Some(p);
        self.drag = Some(super::assign_drag::Drag { from: p, grab, at });
        self.card_hover = Some(self.select_target(p, at).unwrap_or(p));
    }

    /// The select's card from `p` let go at `at`: on a card it can swap with the two players trade slots, anywhere else
    /// it goes back. 1P's cursor stays on its grid.
    pub(super) fn land_select(&mut self, p: usize, at: [f32; 2], out: &mut Vec<Effect>) {
        if self.drag.take().is_none() || self.carry != Some(p) {
            return;
        }
        let to = self.select_target(p, at);
        (self.carry, self.card_hover) = (None, None);
        match to {
            Some(q) => {
                self.swap_players(p, q);
                out.push(Effect::Sound(0));
            }
            None => out.push(Effect::Sound(1)),
        }
    }
}

/// F124: on the local character select every player card takes a tap or a drag (`Act::Grid`), under what each
/// column draws on it. Call before the columns are drawn.
pub(super) fn card_hits(d: &mut Draw, m: &Menu) {
    if m.screen != Screen::Chars || !m.lead().is_some_and(|l| m.select_cards(l)) {
        return;
    }
    for (p, card) in m.card_rects().into_iter().enumerate() {
        d.hit(card, super::pointer::Act::Grid(p));
    }
}
