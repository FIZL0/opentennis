//! F28: a Gauntlet run's rules, set on the Setup page before the run and kept (and saved) for the whole run: the
//! sets each match plays and the Offbeat Rules with First serve (Play's box, `offbeat.rs`). Every rung's match gets
//! them. B858: no handicaps: a run's matches play with none (a run saved with one set plays with none too).
//! A team-up run (its lobby) has none: the room doesn't carry them.

use super::*;
use crate::play::offbeat::Offbeat;

/// The rules a run keeps (all default: one set, no Offbeat Rules, First serve the default, 1P as against
/// the computer in Play; a run saved before them reads as that).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::play::main_menu) struct RunRules {
    /// The sets' index in `SETS`.
    #[serde(default)]
    pub sets: usize,
    #[serde(default)]
    pub offbeat: Offbeat,
    /// First serve: 0 the default (1P: a run is always against the computer), 1-4 that player (in the match's order:
    /// you, [partner,] the computer players), [`SERVE_RANDOM`] Random picked (draws any player on court). A run saved
    /// before B826 kept 0 for "Random", which served 1P against the computer: the same start.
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

/// B826: First serve's Random, picked: the value Play's own First serve keeps for it (`first_serve.rs`), so a run's
/// rules hand it over as is.
const SERVE_RANDOM: u8 = 5;

/// F93: the match flag that turns the shot markers off.
const MARKERS_OFF: &str = "--no-shot-markers";

/// F93: match flags `a` with shot markers off (once).
pub(in crate::play::main_menu) fn markers_off(mut a: Vec<String>) -> Vec<String> {
    if !a.iter().any(|f| f == MARKERS_OFF) {
        a.push(MARKERS_OFF.into());
    }
    a
}

/// F93: the conditions strip's cell for a run's fixed rule: shot markers off, as Challenge's conditions name it.
pub(in crate::play::main_menu) const MARKERS_CELL: (&str, &str) = ("RULES", "Shot markers off");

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

    /// First serve in force with `players` on court: 0 the default, 1-4 a player, [`SERVE_RANDOM`] (a player past
    /// them: the default). Play's own First serve takes it as it is.
    fn serve_choice(&self, players: usize) -> u8 {
        match self.first_serve {
            SERVE_RANDOM => SERVE_RANDOM,
            c if c as usize > players => 0,
            c => c,
        }
    }

    /// What the box shows on First serve with `players` on court (0 Random, else the player): the default shows 1P.
    pub(in crate::play::main_menu) fn serve(&self, players: usize) -> u8 {
        match self.serve_choice(players) {
            SERVE_RANDOM => 0,
            0 => 1,
            c => c,
        }
    }

    /// The box's press on First serve: what it shows steps 1P → … → the last player on court → Random → 1P; landing on
    /// 1P puts it back to the default.
    pub(in crate::play::main_menu) fn cycle_serve(&mut self, players: usize) {
        self.first_serve = match (self.serve(players) + 1) % (players as u8 + 1) {
            1 => 0,
            0 => SERVE_RANDOM,
            n => n,
        };
    }

    /// The rules on by their chips' names, First serve's pick first ("2P serves", "Random serve", then "Bounce,
    /// Turbo"); none: "Off". The default (1P serves) is no rule.
    pub(in crate::play::main_menu) fn rules_list(&self, players: usize) -> String {
        let serve = match self.serve_choice(players) {
            0 => None,
            SERVE_RANDOM => Some("Random serve".to_string()),
            c => Some(format!("{c}P serves")),
        };
        let v: Vec<String> = serve.into_iter().chain(super::super::offbeat::chips(&self.offbeat).into_iter().map(String::from)).collect();
        if v.is_empty() { "Off".into() } else { v.join(", ") }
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

    /// The Setup page's strip cell `row` one step on (`back`: one back): Sets, Games, Mod opponents.
    pub(super) fn gauntlet_rule_step(&mut self, row: SetupRow, back: bool) {
        let g = &mut self.gauntlet;
        let turn = |v: usize, n: usize| (v + if back { n - 1 } else { 1 }) % n;
        match row {
            SetupRow::Sets => g.rules.sets = turn(g.rules.sets.min(SETS.len() - 1), SETS.len()),
            SetupRow::Games => g.games = turn(g.games.min(GAMES.len() - 1), GAMES.len()),
            SetupRow::Mods => g.rules.mods = !g.rules.mods,
            _ => {}
        }
    }

    /// A run's match about to launch (its players seated, `players()` of them): its sets, no handicap for anyone, the
    /// Offbeat Rules and First serve. Play's own First serve is put back once the match is over
    /// (`gauntlet_rules_restore`); Play's Offbeat Rules go back to off after any match.
    pub(super) fn gauntlet_rules_apply(&mut self) {
        let Some(r) = self.gauntlet.run.as_ref().map(|r| r.rules) else { return };
        self.sets = r.sets.min(SETS.len() - 1);
        let n = self.players();
        for p in 0..n {
            self.players[p].handicap = Default::default();
        }
        self.offbeat = r.offbeat;
        self.gauntlet.play_serve.get_or_insert(self.first_serve);
        self.first_serve = r.serve_choice(n);
        if self.first_serve == SERVE_RANDOM {
            // B826: a fresh draw for each rung's match (Play's throws as its setup reaches the confirm screen)
            self.throw_serve_dice();
        }
    }

    /// F93: a run's match flags `a` with shot markers off, whatever the player's own setting (a team-up run's
    /// match gets them from its lobby's launch, `team_kept`).
    pub(super) fn gauntlet_markers_off(&self, a: Vec<String>) -> Vec<String> {
        if self.gauntlet.playing && !self.gauntlet.team { markers_off(a) } else { a }
    }

    /// Back from a run's match: Play's First serve as it was.
    pub(super) fn gauntlet_rules_restore(&mut self) {
        if let Some(s) = self.gauntlet.play_serve.take() {
            self.first_serve = s;
        }
    }
}
