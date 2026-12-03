//! B855: a doubles cup's teams keep their people: the controllers on a team's two seats when its match starts are
//! that team's for the rest of the cup, seated together on its side of every later match's select.

use super::{Dev, Menu};
use crate::play::tournament::Side;

/// The controllers each team of a doubles cup first played with (by entrant), for the cup drawn with `seed`.
#[derive(Clone, Debug, Default)]
pub(in crate::play::main_menu) struct Pairs {
    seed: Option<u64>,
    teams: Vec<[Option<Dev>; 2]>,
}

impl Pairs {
    /// Entrant `e`'s two people in the cup drawn with `seed` (none yet: it hasn't played, or another cup's).
    pub(in crate::play::main_menu) fn of(&self, seed: u64, e: usize) -> [Option<Dev>; 2] {
        if self.seed != Some(seed) {
            return [None; 2];
        }
        self.teams.get(e).copied().unwrap_or([None; 2])
    }

    /// Entrant `e` played with `devs`: a seat of its pair still unknown takes its controller (a team's people never
    /// change once known; a one-person team's partner seat is the first second person to take it).
    fn keep(&mut self, seed: u64, e: usize, devs: [Option<Dev>; 2]) {
        if self.seed != Some(seed) {
            (self.seed, self.teams) = (Some(seed), vec![]);
        }
        if self.teams.len() <= e {
            self.teams.resize(e + 1, [None; 2]);
        }
        let known = &mut self.teams[e];
        for (i, d) in devs.into_iter().enumerate() {
            if known[i].is_none() && d.is_some() && !known.contains(&d) {
                known[i] = d;
            }
        }
    }
}

/// A person's controller (never an open seat or a computer player's).
fn person(d: Option<Dev>) -> Option<Dev> {
    d.filter(|d| matches!(d, Dev::Keys | Dev::Pad(_)))
}

impl Menu {
    /// B855: a doubles cup's match starts: each team of people's two seats' controllers are its pair from now on (the
    /// people it first played with stay its own).
    pub(in crate::play::main_menu) fn tour_keep_pairs(&mut self, at: (usize, usize)) {
        let Some(c) = self.tour.cup.as_ref().filter(|c| self.doubles && c.doubles()) else { return };
        let (seed, sides) = (c.seed, c.sides(at.0, at.1));
        for (s, side) in sides.into_iter().enumerate() {
            let Side::In(e) = side else { continue };
            let devs = [person(self.seats[2 * s]), person(self.seats[2 * s + 1])];
            if c.entry.entrants[e].human() && devs.iter().any(Option::is_some) {
                self.tour.pairs.keep(seed, e, devs);
            }
        }
    }

    /// B855: a doubles cup's select opening on match `at`: a team that has played already gets its own people back on
    /// its side's two seats (1P+2P or 3P+4P) with nobody joining again; a team new to the cup waits for its people.
    pub(in crate::play::main_menu) fn tour_seat_pairs(&mut self, at: (usize, usize)) {
        let Some(c) = self.tour.cup.as_ref() else { return };
        let (seed, sides) = (c.seed, c.sides(at.0, at.1));
        for (s, side) in sides.into_iter().enumerate() {
            let Side::In(e) = side else { continue };
            if !c.entry.entrants[e].human() {
                continue;
            }
            for (i, d) in self.tour.pairs.of(seed, e).into_iter().enumerate() {
                // one controller on one seat (someone who has played for both teams sits with the first)
                if let Some(d) = d.filter(|&d| !self.seats.contains(&Some(d))) {
                    self.seats[2 * s + i] = Some(d);
                    self.bots[2 * s + i] = false;
                }
            }
        }
    }
}
