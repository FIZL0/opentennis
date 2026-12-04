//! M201: Friends here chosen inside a mode's own setup, now that F77's Online toggle replaced the Just me / Friends here
//! / Online switch. On Challenge's match list □ (Tab) turns Friends here on or off: on, every match plays as doubles with
//! player 2 your partner (F54's co-op, they join on the character select). On the Daily page the Doubles daily (□) with
//! player 2 seated by their ✕ is Friends here, and back on the Singles daily it is Just me again. Gauntlet keeps its own
//! doubles run and Match its seat assignment, where a second pad already joins. The choice is remembered across the
//! modes (Gauntlet opens on its doubles run, the Daily page on its Doubles daily) until it's turned off or Online is on;
//! the pages' who's-playing chip names it.

use super::*;

/// The legend's word for Challenge's □ while Friends here is off (it turns it on) and on (back to Just me).
pub(in crate::play::main_menu) const FRIENDS_ON: &str = "Friends here";
pub(in crate::play::main_menu) const FRIENDS_OFF: &str = "Just me";

impl Menu {
    /// Whether Friends here can be chosen here: Online off, no lobby up, not in a team-up.
    pub(in crate::play::main_menu) fn friends_choosable(&self) -> bool {
        on() && self.club.party != Party::Online && !self.online() && !self.challenge.team && !self.gauntlet.team && !self.net.daily.team
    }

    /// Friends here turned on (`true`) or off; off lets player 2's seat go. Whether it changed.
    pub(in crate::play::main_menu) fn friends_set(&mut self, friends: bool) -> bool {
        if !self.friends_choosable() || (self.club.party == Party::Friends) == friends {
            return false;
        }
        self.club.party = if friends { Party::Friends } else { Party::Solo };
        if !friends {
            self.club.mate = None;
        }
        true
    }

    /// Challenge's match list's □: Friends here on or off.
    pub(in crate::play::main_menu) fn challenge_friends_flip(&mut self, out: &mut Vec<Effect>) {
        let friends = self.club.party != Party::Friends;
        out.push(Effect::Sound(if self.friends_set(friends) { 0 } else { 1 }));
    }

    /// The legend's word for Challenge's □ (`None`: no choice here, as in a team-up lobby).
    pub(in crate::play::main_menu) fn challenge_friends_word(&self) -> Option<&'static str> {
        self.friends_choosable().then_some(if self.club.party == Party::Friends { FRIENDS_OFF } else { FRIENDS_ON })
    }

    /// The Daily page's partner seat or Singles / Doubles changed: player 2 seated on the Doubles daily turns Friends
    /// here on (and seats them for Challenge too), the Singles daily is Just me. Player 2 leaving the seat keeps Friends
    /// here on with a computer partner, as their ○ on Challenge's select does.
    pub(in crate::play::main_menu) fn daily_friends_follow(&mut self, duo: bool, mate: Option<Dev>) {
        if !duo {
            self.friends_set(false);
        } else if mate.is_some() {
            self.friends_set(true);
            if self.club.party == Party::Friends {
                self.club.mate = mate;
            }
        }
    }
}

#[cfg(test)]
#[path = "tests_contest.rs"]
mod tests;
