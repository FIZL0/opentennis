//! F90: a cup match's player select works as the normal roster: 1P goes up onto the player cards (↑ above its grid) and
//! moves its card onto its own entrant's (the cards keep their entrants' names, the players move), and on an entrant's
//! card ✕ switches who plays it for this match: a seat open for a person becomes the computer's (its pick open for
//! 1P), a computer's seat opens for a person again. A computer player's card waits on its pick like a person's, so
//! anyone ready can pick its character; a device's ✕ with no seat open takes a computer's seat. Each match's select
//! starts from the entrants as entered, so whoever the computer played for in one match can play the next.
use super::{Dev, Effect, Menu, Player, Press, Screen};

impl Menu {
    /// The device driving a cup's select (its card moves and switches): 1P's device while it's seated on any card,
    /// else the first seated device in slot order (`None`: not a cup's select, or nobody seated).
    pub(super) fn tour_lead(&self) -> Option<Dev> {
        self.tour.pick.filter(|_| !self.tour.online && matches!(self.screen, Screen::Chars | Screen::Confirm))?;
        let seated = |d: &Dev| matches!(d, Dev::Keys | Dev::Pad(_)) && self.seats[..self.players()].contains(&Some(*d));
        self.p1.filter(seated).or_else(|| self.seats[..self.players()].iter().flatten().copied().find(seated))
    }

    /// Whether ✕ up on card `q` of a cup's select switches who plays it: a seat open for a person, or a computer's
    /// (not a team of people's second seat, which its teammate picks for).
    pub(super) fn tour_card_toggles(&self, q: usize) -> bool {
        self.tour_lead().is_some() && q < self.players() && (self.seats[q] == Some(Dev::Open) || self.bot(q) && !self.tour_partner_seat(q))
    }

    /// A seat a device not seated takes with ✕ once no person's seat is open: the first computer player's (it plays
    /// that entrant this match).
    pub(super) fn tour_free_com(&self) -> Option<usize> {
        (0..self.players()).find(|&p| self.bot(p) && !self.tour_partner_seat(p))
    }

    /// 1P's ✕ up on a cup's card that switches (`true`: taken): an open seat becomes the computer's, on the Random card
    /// with its pick open for 1P (the cursor back down on the grid); a computer's opens for a person, the cursor staying
    /// on it.
    pub(super) fn tour_card_toggle(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(q) = self.card_hover.filter(|&q| self.screen == Screen::Chars && self.carry.is_none() && self.tour_card_toggles(q)) else { return false };
        if !k.ok || k.name || self.tour_lead() != Some(dev) {
            return false;
        }
        self.players[q] = Player::fresh();
        if self.seats[q] == Some(Dev::Open) {
            (self.seats[q], self.bots[q], self.card_hover) = (None, true, None);
        } else {
            (self.seats[q], self.bots[q]) = (Some(Dev::Open), false);
        }
        out.push(Effect::Sound(2));
        true
    }
}

impl Menu {
    /// A cup's select opening: nothing up on its cards, no computer pick left over from the last one.
    pub(super) fn tour_roster_fresh(&mut self) {
        (self.card_hover, self.carry, self.com_cursor) = (None, None, Default::default());
    }
}
