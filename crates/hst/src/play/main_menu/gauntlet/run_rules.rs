//! F28: a Gauntlet run's rules, set on the Setup page before the run and kept (and saved) for the whole run: the
//! sets each match plays, a handicap for your side and one for the computer's (Play's confirm screen's levels,
//! `handicap.rs`), and the Offbeat Rules with First serve (Play's box, `offbeat.rs`). Every rung's match gets them.
//! A team-up run (its lobby) has none: the room doesn't carry them.

use super::*;
use crate::play::offbeat::Offbeat;

/// The rules a run keeps (all default: one set, no handicaps, no Offbeat Rules, First serve Random; a run saved before
/// them reads as that).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::play::main_menu) struct RunRules {
    /// The sets' index in `SETS`.
    #[serde(default)]
    pub sets: usize,
    /// Handicap levels (0 none, 1 or 2 weights): your side's (you, and your partner in doubles), the computer side's.
    #[serde(default)]
    pub handicap: [u8; 2],
    #[serde(default)]
    pub offbeat: Offbeat,
    /// First serve: 0 Random, else that player (1P..4P in the match's order: you, [partner,] the computer players).
    #[serde(default)]
    pub first_serve: u8,
    /// F29: mod characters meet you on the ladder too, at the rungs their AI skill fits (off: disc characters only).
    #[serde(default = "on")]
    pub mods: bool,
}

/// F29: Mod opponents as a run saved before the choice read it (mod characters were always on the ladder then).
fn on() -> bool {
    true
}

impl RunRules {
    /// F29: the rules a saved run with none written reads as: the defaults, Mod opponents on.
    pub(in crate::play::main_menu) fn kept() -> RunRules {
        RunRules { mods: true, ..RunRules::default() }
    }

    /// F29: what a saved run leaves out (it reads back as [`RunRules::kept`]).
    pub(in crate::play::main_menu) fn is_kept(&self) -> bool {
        *self == RunRules::kept()
    }

    pub(in crate::play::main_menu) fn is_default(&self) -> bool {
        // F29: Mod opponents shows in the opponents themselves, not as a rule
        RunRules { mods: false, ..*self } == RunRules::default()
    }

    /// First serve in force with `players` on court (a player past them: Random).
    pub(in crate::play::main_menu) fn serve(&self, players: usize) -> u8 {
        if self.first_serve as usize > players { 0 } else { self.first_serve }
    }

    /// The box's press on First serve: the next player on court, past them back to Random.
    pub(in crate::play::main_menu) fn cycle_serve(&mut self, players: usize) {
        self.first_serve = (self.serve(players) + 1) % (players as u8 + 1);
    }

    /// The rules on by their chips' names, First serve's pick first ("1P serves, Bounce, Turbo"); none: "Off".
    pub(in crate::play::main_menu) fn rules_list(&self, players: usize) -> String {
        let serve = (self.serve(players) > 0).then(|| format!("{}P serves", self.serve(players)));
        let v: Vec<String> = serve.into_iter().chain(super::super::offbeat::chips(&self.offbeat).into_iter().map(String::from)).collect();
        if v.is_empty() { "Off".into() } else { v.join(", ") }
    }

    /// The handicaps in words: "None", or "You 1 weight, COM none" ("Your team" in doubles).
    pub(in crate::play::main_menu) fn handicap_words(&self, doubles: bool) -> String {
        let level = |h: u8| if h == 0 { "none" } else { super::super::handicap::label(h) };
        match self.handicap {
            [0, 0] => "None".into(),
            [a, b] => format!("{} {}, COM {}", if doubles { "Your team" } else { "You" }, level(a), level(b)),
        }
    }
}

impl Menu {
    /// The players a run's match has on court (singles 2, doubles 4), for First serve: the run's own format once it's
    /// on, else the Setup page's.
    pub(in crate::play::main_menu) fn gauntlet_court_players(&self) -> usize {
        if self.gauntlet_doubles_run() && !self.gauntlet.team { 4 } else { 2 }
    }

    /// The run on is doubles (no run: the Setup page's Format).
    pub(in crate::play::main_menu) fn gauntlet_doubles_run(&self) -> bool {
        self.gauntlet.run.as_ref().map_or(self.gauntlet.doubles, |r| r.mate.is_some())
    }

    /// The Setup page's strip cell `row` one step on (`back`: one back): Sets, Games, a handicap.
    pub(super) fn gauntlet_rule_step(&mut self, row: SetupRow, back: bool) {
        let g = &mut self.gauntlet;
        let turn = |v: usize, n: usize| (v + if back { n - 1 } else { 1 }) % n;
        match row {
            SetupRow::Sets => g.rules.sets = turn(g.rules.sets.min(SETS.len() - 1), SETS.len()),
            SetupRow::Games => g.games = turn(g.games.min(GAMES.len() - 1), GAMES.len()),
            SetupRow::YourHandicap => g.rules.handicap[0] = turn(g.rules.handicap[0].min(2) as usize, 3) as u8,
            SetupRow::ComHandicap => g.rules.handicap[1] = turn(g.rules.handicap[1].min(2) as usize, 3) as u8,
            SetupRow::Mods => g.rules.mods = !g.rules.mods,
            _ => {}
        }
    }

    /// A run's match about to launch (its players seated, `players()` of them): its sets, each side's handicap, the
    /// Offbeat Rules and First serve. Play's own First serve is put back once the match is over
    /// (`gauntlet_rules_restore`); Play's Offbeat Rules go back to off after any match.
    pub(super) fn gauntlet_rules_apply(&mut self) {
        let Some(r) = self.gauntlet.run.as_ref().map(|r| r.rules) else { return };
        self.sets = r.sets.min(SETS.len() - 1);
        let n = self.players();
        for p in 0..n {
            self.players[p].handicap = r.handicap[(p >= n / 2) as usize];
        }
        self.offbeat = r.offbeat;
        self.gauntlet.play_serve.get_or_insert(self.first_serve);
        self.first_serve = r.serve(n);
    }

    /// Back from a run's match: Play's First serve as it was.
    pub(super) fn gauntlet_rules_restore(&mut self) {
        if let Some(s) = self.gauntlet.play_serve.take() {
            self.first_serve = s;
        }
    }
}
