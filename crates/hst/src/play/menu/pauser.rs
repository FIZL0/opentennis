//! F108, B1068 (ours, the user's ask): with more than one person in the match (local pads, or online), the pause
//! belongs to the player who opened it, for as long as it's open. The pause menu's own pointing hand is drawn in that
//! player's colour (the menus' 1P pink, 2P orange, 3P blue, 4P green) and the top bar reads "P2 paused" in it, in place
//! of "Paused". Only the pauser's presses work the menu: everyone else's buttons (each pad by its seat, the keyboard
//! and the pointer by the keyboard's) are dropped, so nobody else moves the hand, chooses, or resumes. A device no
//! seat holds isn't anyone else's, so it still works. Online the pause carries its seat to the other machines
//! (`netplay.rs` `Msg::Pause`), which show the same colours and hold their own players the same way.
//! Drawing and menu input only: the match is frozen under it, its clock and RNG untouched.

/// Who opened the pause.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pauser {
    /// The seat (0..4: 1P..4P).
    pub seat: usize,
}

impl Pauser {
    pub(super) fn new(seat: usize) -> Self {
        Pauser { seat }
    }

    /// Whether a press from a device driving `seat` (none: a device no seat holds) works the menu.
    pub(super) fn lets(&self, seat: Option<usize>) -> bool {
        seat.is_none_or(|s| s == self.seat)
    }
}

/// The pause's [`Pauser`] for a press from `seat`, only when more than one person plays the match.
pub(super) fn of(seat: Option<usize>, humans: usize) -> Option<Pauser> {
    seat.filter(|_| humans > 1).map(Pauser::new)
}

/// Whether a press from a device driving `seat` works the pause menu: always with no pauser or the menu shut, else
/// only the pauser's own (and a device nobody holds).
pub(super) fn gate(by: Option<Pauser>, open: bool, seat: Option<usize>) -> bool {
    !open || by.is_none_or(|p| p.lets(seat))
}

/// `HST_PAUSE_BY=<1..4>` (for `--shot`, with `HST_PAUSE`): the seat the timed pause opens as.
pub(super) fn shot_seat() -> Option<usize> {
    std::env::var("HST_PAUSE_BY").ok()?.parse::<usize>().ok().filter(|s| (1..=4).contains(s)).map(|s| s - 1)
}

/// The top bar's words, "P1 paused".."P4 paused" (`menu.rs` sets them after its notes).
pub(super) const WORDS: [&str; 4] = ["P1 paused", "P2 paused", "P3 paused", "P4 paused"];

/// Whether `tex` is one of the top bar's "P1 paused".."P4 paused" (set from `first` on), laid out with the bar.
pub(super) fn top_words(tex: super::Tex, first: usize) -> bool {
    matches!(tex, super::Tex::Own(k) if (first..first + WORDS.len()).contains(&k))
}

/// A player's `colour` lifted halfway to white, so the mid-grey hand reads in it (the top bar's words take it as is).
pub(super) fn tint(colour: [f32; 3]) -> [f32; 3] {
    colour.map(|c| (c + 128.0) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole pause long only the pauser's presses count (and a device nobody holds); every other seat's never do.
    #[test]
    fn pauser_holds_the_menu_for_the_whole_pause() {
        let p = Pauser::new(1);
        assert!(p.lets(Some(1)), "the pauser acts");
        assert!(p.lets(None), "a device no seat holds is nobody else's");
        assert!([Some(0), Some(2), Some(3)].into_iter().all(|s| !p.lets(s)), "the other seats never do");
    }

    /// A single person's pause has no pauser (plain "Paused", plain hand, no lock); a pause with no seat (a timed one) neither.
    #[test]
    fn pauser_only_with_two_people() {
        assert_eq!(of(Some(0), 1), None);
        assert_eq!(of(None, 2), None);
        assert_eq!(of(Some(2), 2).map(|p| p.seat), Some(2));
    }
}
