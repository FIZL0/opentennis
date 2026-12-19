//! F75: drop-in players over a paused local match's controller assignment (`pause.rs`). A free controller's ✕ takes
//! a computer player's seat, a person's ○ (not 1P's) hands theirs back to the computer, 1P's △ on a seat does either;
//! Done hands the new seats to the match, which plays them from the moment it resumes (B949, `pause::seat_now`). Which seats may change
//! hands: `match_stats::next::drop_in_open`, read once as the pause opens (none online, in a Challenge or a Daily challenge; a Gauntlet's partner).

use super::*;
use crate::play::controls::{PadSlots, Seat};
use crate::play::drop_in::Seating;

impl Menu {
    /// The seats a drop-in may change hands on: only over a paused local match.
    pub(super) fn drop_in_open(&self) -> [bool; 4] {
        if !self.paused || self.net_pause.is_some() || self.online() {
            return [false; 4];
        }
        self.match_open.unwrap_or_else(|| crate::play::match_stats::next::open_seats(self.players(), false, false))
    }

    /// A free controller's ✕: the first computer seat open to it is its own (true: taken).
    pub(super) fn drop_in_join(&mut self, dev: Dev) -> bool {
        let open = self.drop_in_open();
        let Some(p) = (0..self.players()).find(|&p| open[p] && self.bots[p] && self.seats[p].is_none()) else { return false };
        (self.bots[p], self.seats[p]) = (false, Some(dev));
        true
    }

    /// Seat `p` to the computer, its controller off it (true: it was a person's and may change hands).
    pub(super) fn drop_in_leave(&mut self, p: usize) -> bool {
        if !self.drop_in_open()[p] || self.bots[p] {
            return false;
        }
        (self.bots[p], self.seats[p]) = (true, None);
        true
    }

    /// 1P's △ on seat `p`: a person's to the computer, a computer's opened for a controller to take (true: changed).
    pub(super) fn drop_in_toggle(&mut self, p: usize) -> bool {
        if !self.drop_in_open()[p] {
            return false;
        }
        if self.bots[p] {
            self.bots[p] = false;
            return true;
        }
        self.drop_in_leave(p)
    }
}

/// The assignment's seats as the match takes them (`pads`: the sorted pad list, for `Seat`'s index): a seat a person
/// holds a device on is theirs; one that was the computer's at the start (`was_bots`) with nobody on it stays the
/// computer's; a person's seat whose device is out waits for it, as B254 leaves it.
pub(super) fn seating(seats: [Option<Dev>; 4], bots: [bool; 4], was_bots: [bool; 4], pads: &[Entity]) -> Seating {
    let humans = std::array::from_fn(|s| !bots[s] && (seats[s].is_some() || !was_bots[s]));
    Seating {
        humans,
        pads: std::array::from_fn(|s| match seats[s] {
            Some(Dev::Pad(e)) if humans[s] => Some(e),
            _ => None,
        }),
        seats: std::array::from_fn(|s| match seats[s] {
            _ if !humans[s] => None,
            Some(Dev::Keys) => Some(Seat::Keys),
            Some(Dev::Pad(e)) => pads.iter().position(|x| *x == e).map(Seat::Pad),
            _ => None,
        }),
    }
}

/// The seats a pending drop-in will give the match, as `PadSlots` holds them.
pub(super) fn slots_of(s: &Seating) -> PadSlots {
    PadSlots(s.pads, Some(s.seats))
}

/// Back from a match a drop-in changed (`play::drop_in::take_next`): the menu's seats are the ones it ended on, each
/// person's on their device, the others computer players.
pub(super) fn seats_back(menu: &mut Menu, s: Seating) {
    for p in 0..menu.players() {
        if s.humans[p] {
            menu.bots[p] = false;
            menu.seats[p] = match (s.pads[p], s.seats[p]) {
                (Some(e), _) => Some(Dev::Pad(e)),
                (None, Some(Seat::Keys)) => Some(Dev::Keys),
                _ => menu.seats[p],
            };
        } else {
            (menu.bots[p], menu.seats[p]) = (true, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F75: over a paused local doubles match a free pad's ✕ takes 3P (a computer's), 2P's ○ hands its seat back; the
    /// assignment's Done gives the match those seats; back in the menu they're the menu's.
    #[test]
    fn join_and_hand_back_over_the_pause() {
        let mut w = World::new();
        let [a, b] = [w.spawn_empty().id(), w.spawn_empty().id()];
        let was_bots = [false, false, true, true];
        let mut m = Menu { screen: Screen::Assign, doubles: true, paused: true, seats: [Some(Dev::Keys), Some(Dev::Pad(a)), None, None], bots: was_bots, ..default() };
        let mut out = vec![];
        m.assign_step(Dev::Pad(b), Press { ok: true, ..default() }, Some(Dev::Keys), &mut out);
        assert_eq!((m.seats[2], m.bots), (Some(Dev::Pad(b)), [false, false, false, true]));
        m.assign_step(Dev::Pad(a), Press { back: true, ..default() }, Some(Dev::Keys), &mut out);
        assert_eq!((m.seats[1], m.bots), (None, [false, true, false, true]));
        let s = seating(m.seats, m.bots, was_bots, &[a, b]);
        assert_eq!((s.humans, s.pads, s.seats), ([true, false, true, false], [None, None, Some(b), None], [Some(Seat::Keys), None, Some(Seat::Pad(1)), None]));
        // 1P's △: 4P opened, nobody on it at Done stays the computer's
        m.sel = 3;
        m.assign_step(Dev::Keys, Press { card: true, ..default() }, Some(Dev::Keys), &mut out);
        assert!(!m.bots[3]);
        assert!(!seating(m.seats, m.bots, was_bots, &[a, b]).humans[3]);
        // the menu after the match
        let mut front = Menu { doubles: true, seats: [Some(Dev::Keys), Some(Dev::Pad(a)), None, None], bots: was_bots, ..default() };
        seats_back(&mut front, s);
        assert_eq!((front.seats, front.bots), ([Some(Dev::Keys), None, Some(Dev::Pad(b)), None], [false, true, false, true]));
        // online pauses never open a seat
        m.net_pause = Some([false; 4]);
        assert_eq!(m.drop_in_open(), [false; 4]);
    }

    /// B1172b: over a paused Gauntlet or Challenge match the computer's seats stay the computer's: a spare controller's ✕
    /// and 1P's △ change nothing on them; only a doubles run's partner seat can be taken. (T38: the seats come with the
    /// menu, not from the process-wide flags other tests' launches set.)
    #[test]
    fn only_the_paused_matchs_open_seats_change_hands() {
        use super::super::assign::{Kind, can_join};
        use crate::play::match_stats::next::open_seats;
        let pad = Dev::Pad(Entity::from_raw_u32(7).unwrap());
        let press = |m: &mut Menu, dev: Dev, k: Press| m.assign_step(dev, k, Some(Dev::Keys), &mut vec![]);
        for (what, doubles, fixed, run, taken) in
            [("gauntlet singles", false, false, true, None), ("gauntlet doubles", true, false, true, Some(1)), ("challenge", true, true, false, None), ("local", false, false, false, Some(1))]
        {
            let n = if doubles { 4 } else { 2 };
            let bots = [false, true, true, true];
            let mut m = Menu { screen: Screen::Assign, doubles, paused: true, seats: [Some(Dev::Keys), None, None, None], bots, match_open: Some(open_seats(n, fixed, run)), ..default() };
            for p in (1..n).filter(|&p| taken != Some(p)) {
                m.sel = p;
                press(&mut m, Dev::Keys, Press { card: true, ..default() });
                assert_eq!((m.assign_kind(p), can_join(&m, p)), (Kind::Com, false), "{what}: seat {p}");
            }
            press(&mut m, pad, Press { ok: true, ..default() });
            assert_eq!((1..4).find(|&p| m.seats[p] == Some(pad)), taken, "{what}");
        }
    }
}
