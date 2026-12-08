//! F108 (ours, the user's ask): with more than one person in the match (local pads, or online), the pause screen says
//! who paused: a tag over the dialog, that player's colour (the menus' 1P pink, 2P orange, 3P blue, 4P green) with the
//! menus' pointing hand and "P2 paused". For [`GUARD`] ticks (half a second) after it opens, only the pauser's own
//! presses work it: everyone else's buttons (each pad by its seat, the keyboard and the pointer by the keyboard's)
//! are dropped, so a press meant for the rally doesn't resume or choose. Online the pause carries its seat to the
//! other machines (`netplay.rs` `Msg::Pause`), which show the same tag and hold their own players for the same moment.
//! Drawing and menu input only: the match is frozen under it, its clock and RNG untouched.

/// The guard after the pause opens: 30 ticks of the menu's 60 Hz, half a second.
pub(super) const GUARD: u32 = 30;

/// Who opened the pause, and the guard's ticks left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pauser {
    /// The seat (0..4: 1P..4P).
    pub seat: usize,
    left: u32,
}

impl Pauser {
    pub(super) fn new(seat: usize) -> Self {
        Pauser { seat, left: GUARD }
    }

    /// Whether a press from a device driving `seat` (none: a device no seat holds) works the menu now.
    pub(super) fn lets(&self, seat: Option<usize>) -> bool {
        self.left == 0 || seat == Some(self.seat)
    }

    /// One menu tick.
    pub(super) fn tick(&mut self) {
        self.left = self.left.saturating_sub(1);
    }
}

/// The pause's [`Pauser`] for a press from `seat`, only when more than one person plays the match.
pub(super) fn of(seat: Option<usize>, humans: usize) -> Option<Pauser> {
    seat.filter(|_| humans > 1).map(Pauser::new)
}

/// `HST_PAUSE_BY=<1..4>` (for `--shot`, with `HST_PAUSE`): the seat the timed pause opens as.
pub(super) fn shot_seat() -> Option<usize> {
    std::env::var("HST_PAUSE_BY").ok()?.parse::<usize>().ok().filter(|s| (1..=4).contains(s)).map(|s| s - 1)
}

/// The tag's words, "P1 paused".."P4 paused" (`menu.rs` sets them after its notes).
pub(super) const WORDS: [&str; 4] = ["P1 paused", "P2 paused", "P3 paused", "P4 paused"];

/// The hand's tint in a player's `colour`, lifted halfway to white, so the mid-grey hand reads in it.
pub(super) fn hand_tint(colour: [f32; 3]) -> [f32; 3] {
    colour.map(|c| (c + 128.0) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Inside the guard only the pauser's presses count (a seatless device's neither); after it everyone's do.
    #[test]
    fn guard_lets_only_the_pauser_for_half_a_second() {
        let mut p = Pauser::new(1);
        for _ in 0..GUARD {
            assert!(p.lets(Some(1)), "the pauser acts at once");
            assert!(!p.lets(Some(0)) && !p.lets(Some(3)) && !p.lets(None), "everyone else waits");
            p.tick();
        }
        assert!([Some(0), Some(1), Some(2), Some(3), None].into_iter().all(|s| p.lets(s)), "all free after");
        assert_eq!(GUARD, 30, "half a second of 60 Hz ticks");
    }

    /// A single person's pause has no pauser (no tag, no guard); a pause with no seat (the network's, a timed one) neither.
    #[test]
    fn only_with_two_people() {
        assert_eq!(of(Some(0), 1), None);
        assert_eq!(of(None, 2), None);
        assert_eq!(of(Some(2), 2).map(|p| p.seat), Some(2));
    }
}
