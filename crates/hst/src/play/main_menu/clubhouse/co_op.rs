//! F54 (concept K10, option 1): Friends here on the Clubhouse's who's-playing switch turns Challenge, Gauntlet and Daily
//! into co-op: player 2 plays the partner's seat beside you against the computer, as an online team-up's buddy does.
//! Challenge plays every match as doubles (a singles match's computer player twice, as Open to online does) and
//! Daily the day's team run; Gauntlet opens on its doubles run. Player 2 joins with ✕ on their own pad (or the keyboard,
//! when player 1 plays on a pad): on the character select in Challenge and Gauntlet, on the page in Daily. ○ before
//! their pick leaves the seat to a computer partner again; nobody joined, the computer partners you.

use super::*;

impl Menu {
    /// Whether Friends here makes the solo modes co-op: the Clubhouse's switch on Friends here, no online lobby.
    pub(in crate::play::main_menu) fn co_op(&self) -> bool {
        on() && self.club.party == Party::Friends && !self.online() && !self.challenge.team && !self.gauntlet.team
    }

    /// Player 2's device for a co-op match's partner seat (`None`: the computer partners you).
    pub(in crate::play::main_menu) fn co_op_mate(&self) -> Option<Dev> {
        let p1 = self.p1.unwrap_or(Dev::Keys);
        self.club.mate.filter(|&d| self.co_op() && d != p1 && d != Dev::Open)
    }

    /// Whether `dev` may join as player 2: another device than player 1's, no one in the seat yet.
    pub(in crate::play::main_menu) fn co_op_joins(&self, dev: Dev) -> bool {
        let p1 = self.p1.unwrap_or(Dev::Keys);
        self.co_op() && dev != p1 && dev != Dev::Open && self.co_op_mate().is_none()
    }

    /// A press on a co-op Challenge's character select that seats or unseats player 2 on the partner's card (true:
    /// taken).
    pub(in crate::play::main_menu) fn co_op_seat_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if !self.co_op() || !self.doubles {
            return false;
        }
        if k.ok && !self.seats.contains(&Some(dev)) && self.seats[1].is_none() && self.co_op_joins(dev) {
            (self.seats[1], self.club.mate) = (Some(dev), Some(dev));
            self.players[1].ready = false;
            out.push(Effect::Sound(1));
            return true;
        }
        if k.back && self.seats[1] == Some(dev) && !self.players[1].ready {
            // back to a computer partner, picked by player 1
            (self.seats[1], self.club.mate) = (None, None);
            out.push(Effect::Sound(1));
            return true;
        }
        false
    }

    /// The select opened for a co-op match: player 2 seated again on the partner's card if they played the last one.
    pub(in crate::play::main_menu) fn co_op_reseat(&mut self) {
        if self.doubles && let Some(d) = self.co_op_mate() {
            self.seats[1] = Some(d);
        }
    }
}

impl Menu {
    /// Player 2 seated (`Some`) or gone (`None`) where no character select seats them (Daily's page).
    pub(in crate::play::main_menu) fn co_op_set_mate(&mut self, dev: Option<Dev>) {
        self.club.mate = dev;
    }
}

#[cfg(test)]
#[path = "tests_co_op.rs"]
mod tests;
