//! F14: a Challenge match handed to the menu's launch. [`Menu::challenge_launch`] puts a [`challenge::Setup`] (built
//! by `Progress::setup` from the match table and the progress) on the menu's players, venue and match settings, as
//! the Gauntlet's launch does, so the menu's own `args` gives the match its flags; [`challenge_rules`] then makes the
//! rules flags the match's, whatever the player's own match settings are.
//!
//! Slots: the human (1P's device) is the menu's player 1, the partner in doubles player 2, the computer players
//! players 3 and 4 in their order on the table. The match places menu players 1 and 2 on one team, so the first
//! computer player is match player 1 (the one whose formation the opponents' first point takes) and the second
//! match player 3.
// F13's Challenge screens call it; until then only its tests do.
#![allow(dead_code)]

use bevy::prelude::*;

use super::{COSTUMES, Dev, Effect, GRID, Menu, Player, SETS, Screen};
use crate::play::challenge::{Cpu, Setup, grade_allows};

/// A character pick: (character, costume).
pub(super) type Pick = (usize, usize);

impl Menu {
    /// F14: starts Challenge match `s` with `you` on 1P's device and, in doubles, `partner` beside you as a
    /// computer player (`partner` is unused in singles). Both picks must be ones the match's grade limit allows (the
    /// select offers no others). A computer player with any costume takes the lowest one the human side's same
    /// character isn't wearing.
    pub(super) fn challenge_launch(&mut self, s: &Setup, you: Pick, partner: Pick, out: &mut Vec<Effect>) {
        let mut picks = vec![you];
        if s.doubles {
            picks.push(partner);
        }
        debug_assert!(picks.iter().all(|&(ch, _)| grade_allows(s.grade, ch as u8)), "a pick outside the grade limit");
        let human_side = picks.clone();
        picks.extend(s.cpus.iter().map(|c| cpu_pick(c, &human_side)));
        (self.doubles, self.rematch, self.bots) = (s.doubles, false, [false; 4]);
        self.players = [Player::default(); 4];
        for (p, &(ch, costume)) in picks.iter().enumerate() {
            let cursor = GRID.iter().position(|g| g.0 == ch).unwrap_or(0);
            self.players[p] = Player { cursor, costume, ready: true, ..default() };
        }
        self.seats = [Some(self.p1.unwrap_or(Dev::Keys)), None, None, None];
        self.court = s.court as usize;
        self.umpire = s.umpire;
        self.sets = SETS.iter().position(|&n| n == s.sets as i32).unwrap_or(0);
        self.games = s.games as i32;
        self.screen = Screen::Playing;
        out.extend([Effect::Sound(2), Effect::Launch]);
    }
}

/// A computer player's character and costume.
fn cpu_pick(c: &Cpu, human_side: &[Pick]) -> Pick {
    let ch = c.character as usize;
    let costume = c.costume.map(usize::from).unwrap_or_else(|| (0..COSTUMES).find(|&k| !human_side.contains(&(ch, k))).unwrap_or(0));
    (ch, costume)
}

/// F14: the match's flags `a` (the menu's `args`) with Challenge match `s`'s rules in place of the player's own
/// settings: shot markers off only by the match's rule, the human side's handicap ("x1" one weight, "x2" two;
/// the human and, in doubles, the partner) or none, and the camera fixed at the human's starting end by the match's
/// rule (F19).
pub(super) fn challenge_rules(mut a: Vec<String>, s: &Setup) -> Vec<String> {
    a.retain(|f| f != "--no-shot-markers" && f != "--fixed-camera");
    if let Some(i) = a.iter().position(|f| f == "--handicap") {
        a.drain(i..(i + 2).min(a.len()));
    }
    if s.markers_off {
        a.push("--no-shot-markers".into());
    }
    if s.fixed_camera {
        a.push("--fixed-camera".into());
    }
    if let Some(h) = s.handicap {
        // match slots: the human 0, the partner 2
        let level = (h + 1).to_string();
        let slots: Vec<&str> = if s.doubles { vec![&level, "0", &level, "0"] } else { vec![&level, "0"] };
        a.extend(["--handicap".into(), slots.join(",")]);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play;
    use crate::play::challenge::{Entry, Progress, State};
    use hst_data::fixture;

    fn flag(a: &[String], f: &str) -> Option<String> {
        a.iter().position(|x| x == f).map(|i| a.get(i + 1).cloned().unwrap_or_default())
    }

    /// Every row of the table launches: the match's format, court, umpire, sets and games, and the computer players
    /// in the slots after the human side's (doubles: the human side on one team, the first computer player as match
    /// player 1), with the rules flags the row's.
    #[test]
    fn challenge_setup_launch_every_row() {
        let Ok(mut iso) = fixture::iso() else {
            return fixture::skip("no ISO, skipped");
        };
        let t = hst_data::challenge::read(&mut iso).unwrap();
        for m in &t {
            let id = m.id as usize;
            let mut p = Progress::new(&t);
            p.states[id] = State::Seen;
            let s = p.setup(&t, id, |_| 0);
            let mut menu = Menu { no_marks: true, ..Menu::default() };
            let mut out = Vec::new();
            menu.challenge_launch(&s, (2, 1), (5, 0), &mut out);
            assert!(out.contains(&Effect::Launch), "match {id}");
            let a = challenge_rules(menu.args(&[]), &s);
            assert_eq!(a.contains(&"--singles".to_string()), !m.doubles, "match {id}");
            assert_eq!(flag(&a, "--court"), Some((s.court + 1).to_string()), "match {id}");
            assert_eq!(flag(&a, "--umpire"), Some(s.umpire.to_string()), "match {id}");
            assert_eq!(flag(&a, "--sets"), Some(s.sets_to_win().to_string()), "match {id}");
            assert_eq!(flag(&a, "--games"), Some(m.games.to_string()), "match {id}");
            assert_eq!(a.contains(&"--no-shot-markers".to_string()), m.markers_off, "match {id}");
            assert_eq!(a.contains(&"--fixed-camera".to_string()), m.fixed_camera, "match {id}");
            assert_eq!(play::challenge_setup::Flags::from_args(&a).fixed_camera, m.fixed_camera, "match {id}");
            assert_eq!(flag(&a, "--handicap"), None, "match {id}");
            let cpu = |i: usize| (s.cpus[i].character as usize, s.cpus[i].costume.unwrap() as usize);
            let (chars, outfits) = if m.doubles {
                let (a0, a1) = (cpu(0), cpu(1));
                (format!("2,{},5,{}", a0.0, a1.0), format!("1,{},0,{}", a0.1, a1.1))
            } else {
                let a0 = cpu(0);
                (format!("2,{}", a0.0), format!("1,{}", a0.1))
            };
            assert_eq!((flag(&a, "--chars"), flag(&a, "--outfits")), (Some(chars), Some(outfits)), "match {id}");
        }
    }

    /// A rule's flags replace the player's own; a costume left open avoids the human side's.
    #[test]
    fn challenge_setup_rules_and_open_costume() {
        let base = || vec!["--play".to_string(), "--no-shot-markers".into(), "--fixed-camera".into(), "--handicap".into(), "2,0".into(), "--games".into(), "4".into()];
        let mut s = Setup {
            entry: Entry { id: 0, rank: 0, wins_needed: 4, reward: None, was_cleared: false, cleared_count: 0 },
            doubles: false,
            court: 0,
            umpire: 0,
            sets: 1,
            games: 4,
            grade: None,
            handicap: None,
            fixed_camera: false,
            markers_off: false,
            cpus: vec![],
        };
        assert_eq!(challenge_rules(base(), &s), ["--play", "--games", "4"]);
        (s.markers_off, s.handicap, s.fixed_camera) = (true, Some(1), true);
        assert_eq!(challenge_rules(base(), &s), ["--play", "--games", "4", "--no-shot-markers", "--fixed-camera", "--handicap", "2,0"]);
        s.doubles = true;
        assert_eq!(flag(&challenge_rules(base(), &s), "--handicap"), Some("2,0,2,0".into()));
        let open = Cpu { character: 3, costume: None, setup: 3 };
        assert_eq!(cpu_pick(&open, &[(3, 0), (3, 1)]), (3, 2));
        assert_eq!(cpu_pick(&open, &[(4, 0)]), (3, 0));
    }
}
