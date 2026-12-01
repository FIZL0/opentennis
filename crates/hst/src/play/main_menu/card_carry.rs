//! F31: 1P moves players between slots on the local Ready to play? screen, as on the controllers screen. ✕ on a
//! player card picks it up (it lifts off, its slot left a dashed outline), the arrows carry it over the other slots
//! (the one it would swap with rings gold), ✕ drops it there: the two players trade slots, picks, handicaps and
//! controllers with them (humans and computer players, either team). ○ puts it back; ✕ on its own slot picks that
//! card again, as before. The look and the "1P's slot never left without a controller" rule are the controllers
//! screen's (`assign_drag.rs`).

use super::{CONFIRM_ROWS, Dev, Draw, Effect, Menu, Press, Quad, Screen};

impl Menu {
    /// Whether the player cards can be carried here: the local Ready to play? screen of a free match (a cup's or a
    /// Challenge's slots are fixed).
    pub(super) fn carries_cards(&self) -> bool {
        self.screen == Screen::Confirm && !self.online() && self.tour.pick.is_none() && self.contest.is_none() && self.picking.is_none()
    }

    /// Whether trading seats `p` and `q` would leave 1P's seat without a controller (the controllers screen's rule).
    pub(super) fn empties_1p(&self, p: usize, q: usize) -> bool {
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

    /// The slot the carried card hovers over (the focused plate).
    pub(super) fn carry_over(&self) -> Option<usize> {
        self.carry.and(self.sel.checked_sub(CONFIRM_ROWS).filter(|&q| q < self.players()))
    }

    /// Slots `p` and `q` trade players: their controllers, computer players, picks (handicaps with them) and grid
    /// scrolls. A new device on 1P's slot drives the menus from here.
    pub(super) fn swap_players(&mut self, p: usize, q: usize) {
        self.seats.swap(p, q);
        self.bots.swap(p, q);
        self.players.swap(p, q);
        self.scroll.swap(p, q);
        self.followed.swap(p, q);
        if let Some(d @ (Dev::Keys | Dev::Pad(_))) = self.seats[self.first_seat()] {
            self.p1 = Some(d);
        }
    }

    /// A press on the Ready to play? screen while a card is carried, or ✕ picking one up (`true`: taken). Only 1P's
    /// device and the keyboard carry; ✕ on the carried card's own slot falls through (that card picked again).
    pub(super) fn card_carry_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if !self.carries_cards() || self.carry.is_some_and(|p| p >= self.players()) {
            self.carry = None;
            return false;
        }
        if !(self.lead() == Some(dev) || dev == Dev::Keys) {
            // another device that tapped the strip waits while 1P carries a card
            return self.carry.is_some();
        }
        let Some(from) = self.carry else {
            let p = self.sel.wrapping_sub(CONFIRM_ROWS);
            if k.ok && !k.name && p < self.players() && self.card_carriable(p) {
                self.carry = Some(p);
                out.push(Effect::Sound(2));
                return true;
            }
            return false;
        };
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
