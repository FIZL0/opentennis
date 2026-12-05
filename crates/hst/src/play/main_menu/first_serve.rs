//! F32b: who serves first in a local match. Offbeat Rules' First serve shows the default until the player changes it:
//! Random when both sides have a person on them (the menu's own dice, `Menu::serve_dice`, thrown as the setup reaches
//! the confirm screen, never the match's generators, draws one of the players on court), else 1P as in the original.
//! B818: against a side of computer players the player can still pick Random, which then really draws among every
//! player on court (computer players too), or another player; only a choice that differs from the default counts as a
//! rule on and shows on the confirm strip. The match gets the server as `--first-server`; a rematch keeps the same
//! server, a saved match its start flags.
use super::*;
use crate::play::first_server::FirstServer;

/// The rule's words by what it shows (Random, then the players).
pub(super) const CHOICES: [&str; 5] = ["Random", "1P", "2P", "3P", "4P"];

/// `Menu::first_serve`'s value for Random picked by the player (0 is the default, 1-4 a player).
const RANDOM: u8 = 5;

impl Menu {
    /// The First serve choice in force: 0 the default, 1-4 a player on court, [`RANDOM`]; a player no longer on court
    /// (3P or 4P after a switch to singles) is the default.
    pub(super) fn first_serve_choice(&self) -> u8 {
        match self.first_serve {
            RANDOM => RANDOM,
            c if c as usize > self.players() => 0,
            c => c,
        }
    }

    /// Whether both sides have a person on them: the default is Random then, else 1P.
    fn people_on_both_sides(&self) -> bool {
        let human: Vec<bool> = (0..self.players()).map(|p| matches!(self.seats[p], Some(Dev::Keys | Dev::Pad(_)))).collect();
        hst_base::first_serve::random(&human, self.doubles, 0).is_some()
    }

    /// What the rule shows, as an index into [`CHOICES`] (0 Random, else the player).
    pub(super) fn first_serve_shown(&self) -> u8 {
        match self.first_serve_choice() {
            RANDOM => 0,
            0 if self.people_on_both_sides() => 0,
            0 => 1,
            c => c,
        }
    }

    /// What the default shows (an index into [`CHOICES`]): Random with a person on each side, else 1P.
    fn first_serve_default(&self) -> u8 {
        if self.people_on_both_sides() { 0 } else { 1 }
    }

    /// Whether First serve differs from its default now (a rule on): a pick the seats have since made the default
    /// (1P after 2P went to the computer, Random after a person took the other side) isn't one.
    pub(super) fn first_serve_set(&self) -> bool {
        self.first_serve_choice() != 0 && self.first_serve_shown() != self.first_serve_default()
    }

    /// The menu player (0-3) who serves first, and whether the rule chose them (else the default: Random's draw or the
    /// original's 1P).
    pub(super) fn first_server(&self) -> (usize, bool) {
        let p = match self.first_serve_shown() {
            // Random: everyone on court can be drawn, whoever is a person
            0 => hst_base::first_serve::random(&[true; 4][..self.players()], self.doubles, self.serve_dice).unwrap_or(0),
            c => c as usize - 1,
        };
        (p, self.first_serve_set())
    }

    /// The rule box's press on First serve: what it shows steps Random → 1P → … → the last player on court → Random;
    /// landing on the default puts it back to the default.
    pub(super) fn cycle_first_serve(&mut self) {
        let next = (self.first_serve_shown() + 1) % (self.players() as u8 + 1);
        self.first_serve = match next {
            n if n == self.first_serve_default() => 0,
            0 => RANDOM,
            n => n,
        };
    }

    /// A fresh Random draw for the next match (the confirm screen shows it before Start).
    pub(super) fn throw_serve_dice(&mut self) {
        self.serve_dice = crate::bug_record::dice();
    }

    /// The strip's words for the server: "2P serves".
    pub(super) fn first_server_words(&self) -> String {
        format!("{}P serves", self.first_server().0 + 1)
    }

    /// The strip's note on who serves: only when the player picked a First serve rule other than the default (B947:
    /// the default, 1P or a Random draw, tells nothing).
    pub(super) fn first_server_note(&self) -> Option<String> {
        self.first_serve_set().then(|| self.first_server_words())
    }

    /// `--first-server` for the match (none for 1P, the original's start).
    pub(super) fn first_server_flags(&self) -> Vec<String> {
        let (p, _) = self.first_server();
        FirstServer(hst_base::first_serve::slot_of(p, self.doubles)).flag().into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B818: against the computer the default is 1P with nothing on the strip; Random picked there draws every player
    /// on court, the computer's too; with a person on each side Random is the default, and picking it again is no rule.
    #[test]
    fn first_serve_default_against_the_computer_is_1p_and_random_draws() {
        let mut m = Menu { seats: [Some(Dev::Keys), None, None, None], ..Default::default() };
        for d in 0..16u64 {
            m.serve_dice = d << 24;
            assert_eq!((m.first_serve_shown(), m.first_server(), m.first_server_note()), (1, (0, false), None));
            assert!(m.first_server_flags().is_empty(), "the original's start");
        }
        m.cycle_first_serve();
        m.cycle_first_serve();
        assert_eq!((m.first_serve_shown(), m.first_serve_set()), (0, true), "1P → 2P → Random");
        let drawn: std::collections::BTreeSet<_> = (0..32u64).map(|d| { m.serve_dice = d << 24; m.first_server_note().unwrap() }).collect();
        assert_eq!(drawn, ["1P serves".to_string(), "2P serves".into()].into(), "the computer player can be drawn");
        m.doubles = true;
        let drawn: std::collections::BTreeSet<_> = (0..32u64).map(|d| { m.serve_dice = d << 24; m.first_server().0 }).collect();
        assert_eq!(drawn, [0, 1, 2, 3].into(), "doubles: all four");
        m.cycle_first_serve();
        assert_eq!((m.first_serve, m.first_server_note()), (0, None), "Random → 1P: the default again");
        // a person on each side: Random by default, and the strip names the draw
        m.doubles = false;
        m.seats[1] = Some(Dev::Keys);
        assert_eq!((m.first_serve_shown(), m.first_serve_set(), m.first_server_note()), (0, false, None));
        m.cycle_first_serve();
        m.cycle_first_serve();
        assert_eq!((m.first_serve, m.first_server()), (2, (1, true)), "Random → 1P → 2P");
        m.cycle_first_serve();
        assert_eq!(m.first_serve, 0, "→ Random, the default");
        // a pick the seats turn into the default is no rule
        m.cycle_first_serve();
        assert_eq!((m.first_serve, m.first_serve_set()), (1, true), "1P picked with a person each side");
        m.seats[1] = None;
        assert_eq!((m.first_serve_set(), m.first_server_note(), m.rules_label()), (false, None, Some("Rules")), "2P now the computer: 1P is the default");
    }

    /// B947: with no First serve rule picked the setup shows no serve line, whoever is on court and whatever the dice.
    #[test]
    fn default_setup_shows_no_serve_line() {
        for seats in [[Some(Dev::Keys), None, None, None], [Some(Dev::Keys), Some(Dev::Keys), None, None]] {
            for doubles in [false, true] {
                let mut m = Menu { seats, doubles, ..Default::default() };
                for d in 0..16u64 {
                    m.serve_dice = d << 24;
                    assert_eq!(m.first_server_note(), None, "{seats:?} doubles {doubles} dice {d}");
                    assert_eq!(m.rules_label(), Some("Rules"));
                }
            }
        }
    }
}
