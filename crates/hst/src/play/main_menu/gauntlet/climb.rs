//! F91: the climb past the top of the ladder. Once a run has beaten the top rung (King on the disc), its next computer
//! players are raised step by step the way the Daily challenge's tiers are (a CPU override: stats and skill level),
//! ending at Superstar with all S grades; every match after that stays there.

use super::*;
use crate::play::cpu_override::Override;

/// The climb's steps past the top rung.
pub(super) const STEPS: usize = 3;
/// Each step's skill level (AI rank): King, King, Superstar.
const RANKS: [u8; STEPS] = [15, 15, 16];
/// Each step's best grade (5 A, 6 S); a grade is it or one below, the same one below for the whole run so each grade
/// only rises (the last step all S).
const TOP_GRADE: [u8; STEPS] = [5, 6, 6];
/// The grades' letters, F (0) to S (6), as the character select shows them.
const LETTERS: &[u8; 7] = b"FEDCBAS";

impl Run {
    /// The climb step the next match is on (0: the first match after the top rung was beaten); `None` below the top
    /// or on the top rung's first match.
    pub(super) fn climb_step(&self, l: &[Rung]) -> Option<usize> {
        let top = l.last()?.rank;
        let past = self.beaten.iter().filter(|b| b.rank >= top).count();
        (self.rank >= top && past > 0).then(|| (past - 1).min(STEPS - 1))
    }

    /// The override the next match's computer players play on (none below the climb).
    pub(in crate::play::main_menu) fn raised(&self, l: &[Rung]) -> Override {
        let Some(s) = self.climb_step(l) else { return Override::default() };
        let mut d = Dice::new(self.seed ^ 0x636C_696D_62F9_1000);
        let stats = std::array::from_fn(|_| {
            let below = d.below(2) as u8;
            if s + 1 == STEPS { 6 } else { TOP_GRADE[s] - below }
        });
        Override { stats: Some(stats), rank: Some(RANKS[s]) }
    }

    /// The skill level the `i`th match won was played at: its rung's, or its climb step's.
    pub(super) fn beat_rank(&self, l: &[Rung], i: usize) -> u8 {
        let Some(b) = self.beaten.get(i) else { return self.rank };
        let top = l.last().map_or(u8::MAX, |t| t.rank);
        let before = self.beaten[..i].iter().filter(|b| b.rank >= top).count();
        if b.rank >= top && before > 0 { RANKS[(before - 1).min(STEPS - 1)] } else { b.rank }
    }
}

/// An override's grades as letters ("SSASA"; none: empty).
pub(super) fn letters(o: &Override) -> String {
    o.stats.map_or(String::new(), |g| g.iter().map(|&g| LETTERS[g.min(6) as usize] as char).collect())
}

/// The Ladder card's line about the climb: what beating the top rung brings, the step the next match is on, or that
/// it stays at Superstar. `None` below the top rung.
pub(super) fn line(r: &Run, l: &[Rung]) -> Option<String> {
    let top = l.last()?;
    if r.rank < top.rank {
        return None;
    }
    Some(match r.climb_step(l) {
        None => format!("Beat {} and the computer players get stronger, up to Superstar", rank_name(top.rank)),
        Some(_) if r.beaten.iter().filter(|b| b.rank >= top.rank).count() > STEPS => "Superstar, all S grades: every win from here stays at the top".to_string(),
        Some(s) => {
            let o = r.raised(l);
            format!("Past the top, step {} of {STEPS}: {} level, grades {}", s + 1, rank_name(o.rank.unwrap_or(r.rank)), letters(&o))
        }
    })
}

impl Menu {
    /// The override the run's next match hands its computer players (none below the climb). F94: a team-up run's too,
    /// on every machine (the host's run, the same ladder); its launch takes the one the host's wire carries.
    pub(in crate::play::main_menu) fn gauntlet_raised(&self) -> Override {
        self.gauntlet.run.as_ref().map_or_else(Override::default, |r| r.raised(&self.gauntlet_ladder()))
    }

    /// At the launch: a climbing run's match flags with its computer players' override in their match slots (1, and
    /// 3 in doubles); a team-up run's come from the lobby's wire (`team_kept`).
    pub(super) fn gauntlet_raised_flags(&self, a: Vec<String>) -> Vec<String> {
        if !self.gauntlet.playing || self.gauntlet.team {
            return a;
        }
        Self::gauntlet_raised_into(a, self.gauntlet_raised(), self.doubles)
    }

    /// Match flags `a` with override `o` on the computer players' match slots (1, and 3 in doubles), in place of any
    /// earlier `--cpu-overrides`; `a` as it is when `o` is none.
    pub(in crate::play::main_menu) fn gauntlet_raised_into(mut a: Vec<String>, o: Override, doubles: bool) -> Vec<String> {
        if o.is_none() {
            return a;
        }
        if let Some(i) = a.iter().position(|f| f == "--cpu-overrides") {
            a.drain(i..(i + 2).min(a.len()));
        }
        let mut slots = [Override::default(); 4];
        slots[1] = o;
        if doubles {
            slots[3] = o;
        }
        if let Some(f) = crate::play::cpu_override::flag(&slots) {
            a.extend(["--cpu-overrides".into(), f]);
        }
        a
    }
}
