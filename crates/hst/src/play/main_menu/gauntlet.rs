//! F7: Gauntlet mode (concept K1, option A: the rank ladder). A row of its own on the main menu: pick a starting rank
//! (and a character, and the games in the set), then play computer players one after another, each win a rung up the
//! ladder of the computer players' ranks (the disc's AI table: a character in a costume plays at one rank), until a
//! loss ends the run. Between matches the Ladder page, whose Play opens the character select on the last pick to keep
//! or change (F26); at the end the Run over page with the best run. The run under way and the best run are kept
//! between sessions (`save_game::gauntlet`).

use std::sync::Mutex;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::home::{self, MUTED, OFF, ON, PAPER, fit_text, para};
use super::{CHAR_NAMES, CHARS, COSTUMES, COURTS, Dev, Draw, Effect, GAMES, GOLD, GRID, INK, Menu, Player, Press, RANK_NAMES, Screen, Tex, UMPIRES, WHITE, Who, dice, face_frame, pointer};
use crate::play::save_game;
use crate::play::tournament::Dice;

/// A rung of the ladder: a rank and every (character, costume) a computer player plays it on, in singles.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Rung {
    pub rank: u8,
    pub picks: Vec<(usize, usize)>,
}

/// The ladder, lowest rank first: one rung for each rank some disc character plays at in some costume.
pub(super) fn ladder(ranks: &[u8]) -> Vec<Rung> {
    ladder_of(ranks, false)
}

/// F34: the singles ladder, or (`doubles`) the team-up ladder of the computer players' doubles ranks.
pub(super) fn ladder_of(ranks: &[u8], doubles: bool) -> Vec<Rung> {
    let mut v: Vec<Rung> = Vec::new();
    for ch in 0..CHARS {
        for co in 0..COSTUMES {
            let rank = super::com_rank(ranks, ch, co, doubles) as u8;
            match v.iter_mut().find(|r| r.rank == rank) {
                Some(r) => r.picks.push((ch, co)),
                None => v.push(Rung { rank, picks: vec![(ch, co)] }),
            }
        }
    }
    v.sort_by_key(|r| r.rank);
    v
}

/// The disc's AI ranks by row, read with the menu's text (`read_text`).
static RANKS: Mutex<Vec<u8>> = Mutex::new(Vec::new());

pub(super) fn set_ranks(r: &[u8]) {
    *RANKS.lock().unwrap_or_else(|e| e.into_inner()) = r.to_vec();
}

fn rungs() -> Vec<Rung> {
    ladder(&RANKS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// F34: the team-up ladder (doubles ranks).
fn team_rungs() -> Vec<Rung> {
    ladder_of(&RANKS.lock().unwrap_or_else(|e| e.into_inner()), true)
}

/// Rank `r`'s name, short ("Lv 3", "Tier II", "Master").
pub(super) fn rank_name(r: u8) -> &'static str {
    RANK_NAMES.get(r as usize).copied().unwrap_or("COM").trim_start_matches("Tennis ")
}

/// The rung a rank is on: the first at or above it (past the top: the top).
fn rung_of(l: &[Rung], rank: u8) -> usize {
    l.iter().position(|r| r.rank >= rank).unwrap_or(l.len().saturating_sub(1))
}

/// A match won on the way: the rank beaten, the character it was on, the games (yours first).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Beat {
    pub rank: u8,
    pub foe: usize,
    pub games: [i32; 2],
}

/// A run under way.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Run {
    pub seed: u64,
    /// The rank it started at, and the rank of the next match.
    pub start: u8,
    pub rank: u8,
    /// Your character and costume (F26: the latest pick, made again before each match), and the next computer player's.
    pub you: (usize, usize),
    pub foe: (usize, usize),
    /// Games in the one set each match plays.
    pub games: i32,
    pub beaten: Vec<Beat>,
    /// B794: you play with the other hand (Select on the roster), as last picked.
    #[serde(default)]
    pub swap: bool,
    /// F34: a team-up run's second computer player (the first is `foe`); `None`: a singles run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pair: Option<(usize, usize)>,
}

impl Run {
    /// A run from rung `start`, on character `you` (`None`: drawn now), its first computer player drawn.
    pub fn new(l: &[Rung], start: usize, you: Option<usize>, games: i32, seed: u64) -> Run {
        let mut d = Dice::new(seed);
        let you = you.unwrap_or_else(|| d.below(CHARS));
        let rank = l.get(start).map_or(0, |r| r.rank);
        let mut r = Run { seed, start: rank, rank, you: (you, 0), foe: (0, 0), games, beaten: Vec::new(), swap: false, pair: None };
        r.draw_foe(l);
        r
    }

    /// F34: a team-up run from rung `start` of the doubles ladder `l`, `you` the host's pick (for the faces): each
    /// match a pair of the rung's computer players, two characters.
    pub fn team(l: &[Rung], start: usize, you: (usize, usize), games: i32, seed: u64) -> Run {
        let mut r = Run::new(l, start, Some(you.0), games, seed);
        (r.you, r.pair) = (you, Some((0, 0)));
        r.draw_foe(l);
        r
    }

    pub fn wins(&self) -> usize {
        self.beaten.len()
    }

    /// The next computer player: one of its rung's, drawn, another character than yours where the rung has one.
    fn draw_foe(&mut self, l: &[Rung]) {
        let Some(rung) = l.get(rung_of(l, self.rank)) else { return };
        let mut d = Dice::new(self.seed ^ (self.wins() as u64 + 1).wrapping_mul(0x2545_F491_4F6C_DD1D));
        let others: Vec<_> = rung.picks.iter().copied().filter(|p| p.0 != self.you.0).collect();
        let from = if others.is_empty() { &rung.picks } else { &others };
        self.foe = from[d.below(from.len())];
        if self.pair.is_some() {
            // F34: the foe's partner, another character of the same rung (yours and the foe's avoided where it can)
            let apart: Vec<_> = rung.picks.iter().copied().filter(|p| p.0 != self.foe.0 && p.0 != self.you.0).collect();
            let apart = if apart.is_empty() { rung.picks.iter().copied().filter(|p| *p != self.foe).collect() } else { apart };
            self.pair = Some(apart.get(d.below(apart.len().max(1))).copied().unwrap_or(self.foe));
        }
    }

    /// The match won, by `games` (yours first): a rung up (at the top: another of the top's), the next drawn.
    pub fn won(&mut self, l: &[Rung], games: [i32; 2]) {
        self.beaten.push(Beat { rank: self.rank, foe: self.foe.0, games });
        let at = rung_of(l, self.rank);
        self.rank = l.get(at + 1).or(l.get(at)).map_or(self.rank, |r| r.rank);
        self.draw_foe(l);
    }

    /// The match's two sides: yours (in another costume if the computer player has yours on your character too), then
    /// the computer player's.
    pub fn match_picks(&self) -> [(usize, usize); 2] {
        let mut you = self.you;
        if you == self.foe {
            you.1 = (you.1 + 1) % COSTUMES;
        }
        [you, self.foe]
    }
}

/// The best run: most wins, then the highest rank faced.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Best {
    pub wins: usize,
    pub start: u8,
    pub top: u8,
}

impl Best {
    /// The run's best: the highest rank played (`played`: the last match was; given up, it wasn't).
    pub(super) fn of(r: &Run, played: bool) -> Best {
        let top = if played { r.rank } else { r.beaten.last().map_or(r.start, |b| b.rank) };
        Best { wins: r.wins(), start: r.start, top }
    }

    pub(super) fn beats(&self, o: Option<&Best>) -> bool {
        o.is_none_or(|o| (self.wins, self.top) > (o.wins, o.top))
    }
}

/// What's kept on disk: the run under way and the best run.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Saved {
    pub run: Option<Run>,
    pub best: Option<Best>,
    /// F34: the best team-up run this machine played in (kept apart from the solo run and best).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<Best>,
}

/// The kept text, read at start and as last written (the main menu's card reads it every frame).
static SAVED: Mutex<Option<Saved>> = Mutex::new(None);

pub(super) fn saved() -> Saved {
    SAVED.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

/// Startup: the kept run and best read once.
fn load() {
    let s = save_game::gauntlet::read().and_then(|t| serde_json::from_str(&t).ok());
    *SAVED.lock().unwrap_or_else(|e| e.into_inner()) = s;
}

/// `Effect::GauntletSave`: the run under way (or none) and the best written.
pub(super) fn save(m: &Menu) {
    let s = saved_text(m, saved());
    let s = if m.gauntlet.team { s } else { Saved { run: m.gauntlet.run.clone(), best: m.gauntlet.best, ..s } };
    match serde_json::to_string(&s) {
        Ok(t) => {
            if let Err(e) = save_game::gauntlet::write(&t) {
                warn!("gauntlet.json: {e}");
            }
        }
        Err(e) => warn!("gauntlet.json: {e}"),
    }
    *SAVED.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
}

/// F34: what `save` keeps: a team-up run's best as the team best, the solo run and best as they were (a team run itself
/// isn't kept: it lives in its lobby).
pub(super) fn saved_text(m: &Menu, old: Saved) -> Saved {
    if m.gauntlet.team { Saved { team: m.gauntlet.best, ..old } } else { old }
}

/// The main menu card's facts: the run under way ("3 wins, next Tier II") and the best run.
pub(super) fn card() -> (Option<String>, Option<String>) {
    let s = saved();
    let run = s.run.map(|r| format!("{} win{}, next {}", r.wins(), if r.wins() == 1 { "" } else { "s" }, rank_name(r.rank)));
    let best = s.best.map(|b| format!("{} win{}", b.wins, if b.wins == 1 { "" } else { "s" }));
    (run, best)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Page {
    /// The start-rank pick.
    #[default]
    Setup,
    /// Between matches: the ladder, the next computer player.
    Ladder,
    /// The run ended on a loss (or Give up).
    Over,
}

/// The Setup page's rows.
pub(super) const SETUP_ROWS: [&str; 3] = ["Start rank", "Games", "Start"];

/// A finished run, for the Run over page.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Over {
    pub run: Run,
    /// The loss's games (yours first); `None`: given up.
    pub lost: Option<[i32; 2]>,
    pub new_best: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Gauntlet {
    pub page: Page,
    /// The Setup page's picks: the starting rung, your character (`None`: Random), the games' index in [`GAMES`].
    pub start: usize,
    pub you: Option<usize>,
    /// B794: your costume on that character and your hand swap, picked on the roster.
    pub costume: usize,
    pub swap: bool,
    pub games: usize,
    pub run: Option<Run>,
    pub best: Option<Best>,
    pub over: Option<Over>,
    /// A run's match is out on court.
    pub playing: bool,
    /// F34: the pages show the lobby's team-up run (its best the team best), not the solo one.
    pub team: bool,
}

impl Default for Gauntlet {
    fn default() -> Self {
        Gauntlet { page: Page::Setup, start: 0, you: None, costume: 0, swap: false, games: 1, run: None, best: None, over: None, playing: false, team: false }
    }
}

impl Gauntlet {
    /// The ladder this run climbs: the singles one, or a team-up run's doubles one.
    pub(super) fn ladder(&self) -> Vec<Rung> {
        if self.team { team_rungs() } else { rungs() }
    }
}

mod draw;
mod step;
#[cfg(test)]
mod tests;

pub(super) use draw::{layout, picture};
pub(super) use step::{faces, sample};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, load);
}

// ---- the pages laid out: wide, the list beside its panel; narrow, the panel alone (scaled, never stretched) ----

