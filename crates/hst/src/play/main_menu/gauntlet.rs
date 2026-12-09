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
use super::{CHAR_NAMES, CHARS, COSTUMES, COURTS, Dev, Draw, Effect, GAMES, GOLD, INK, Menu, Player, Press, RANK_NAMES, SETS, Screen, Tex, UMPIRES, WHITE, Who, dice, face_frame, pointer};
use crate::play::save_game;
use crate::play::tournament::Dice;
// F95: the computer teams' play styles, for the Daily challenge's draw too
pub(super) use partner::{TeamStyle, TeamStyles, set_team_styles, team_allowed, team_styles};

/// A Gauntlet player's character: a disc character, or (F30) a mod character by its id (kept by id, not by its place
/// in the menu's mod list, which changes as mods come and go). Saved as the bare number or the id's text, so runs kept
/// before mod characters could play still read.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub(super) enum Char {
    Disc(usize),
    Mod(String),
}

impl Char {
    /// The disc character's number (a mod character: none).
    pub(super) fn disc(&self) -> Option<usize> {
        match self {
            Char::Disc(c) => Some(*c),
            Char::Mod(_) => None,
        }
    }
}

/// F30: a mod character the ladder can draw as a computer player: its id, its AI row and the costumes it can play.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ModFoe {
    pub id: String,
    pub ai_row: usize,
    pub costumes: Vec<usize>,
}

/// A rung of the ladder: a rank and every (character, costume) a computer player plays it on, in singles.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Rung {
    pub rank: u8,
    pub picks: Vec<(Char, usize)>,
}

/// The ladder, lowest rank first: one rung for each rank some disc character plays at in some costume.
pub(super) fn ladder(ranks: &[u8]) -> Vec<Rung> {
    ladder_of(ranks, false)
}

/// F34: the singles ladder, or (`doubles`) the team-up ladder of the computer players' doubles ranks.
pub(super) fn ladder_of(ranks: &[u8], doubles: bool) -> Vec<Rung> {
    ladder_with(ranks, &[], doubles)
}

/// F30: the ladder with the mod characters `mods` on it too, each costume at the rank its AI row gives it (the row the
/// match plays it on, as a disc character's costume).
pub(super) fn ladder_with(ranks: &[u8], mods: &[ModFoe], doubles: bool) -> Vec<Rung> {
    let disc = (0..CHARS).flat_map(|ch| (0..COSTUMES).map(move |co| (Char::Disc(ch), ch, co)));
    let modded = mods.iter().flat_map(|m| m.costumes.iter().map(|&co| (Char::Mod(m.id.clone()), m.ai_row, co)));
    let mut v: Vec<Rung> = Vec::new();
    for (who, row, co) in disc.chain(modded) {
        let rank = super::com_rank(ranks, row, co, doubles) as u8;
        match v.iter_mut().find(|r| r.rank == rank) {
            Some(r) => r.picks.push((who, co)),
            None => v.push(Rung { rank, picks: vec![(who, co)] }),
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

/// B800: the disc's AI ranks by row, as the ladder reads them (the Random card's difficulty picker draws by them too).
pub(super) fn com_ranks() -> Vec<u8> {
    RANKS.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// B800: the Gauntlet tests' rank table, for other menu tests that read the shared ranks (one table for all).
#[cfg(test)]
pub(super) fn test_ranks() -> Vec<u8> {
    tests::ranks()
}

fn rungs() -> Vec<Rung> {
    ladder(&RANKS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// F30: the singles ladder with the mod characters `mods` on it.
fn rungs_with(mods: &[ModFoe]) -> Vec<Rung> {
    ladder_with(&RANKS.lock().unwrap_or_else(|e| e.into_inner()), mods, false)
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
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Beat {
    pub rank: u8,
    pub foe: Char,
    pub games: [i32; 2],
    /// F37: a doubles run's second opponent in that match.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pair: Option<Char>,
}

/// A run under way.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Run {
    pub seed: u64,
    /// The rank it started at, and the rank of the next match.
    pub start: u8,
    pub rank: u8,
    /// Your character and costume (F26: the latest pick, made again before each match), and the next computer player's.
    pub you: (Char, usize),
    pub foe: (Char, usize),
    /// Games in the one set each match plays.
    pub games: i32,
    pub beaten: Vec<Beat>,
    /// B794: you play with the other hand (Select on the roster), as last picked.
    #[serde(default)]
    pub swap: bool,
    /// F34: a team-up run's second computer player (the first is `foe`); `None`: a singles run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pair: Option<(Char, usize)>,
    /// F37: a doubles run's partner on your side (a computer player, or a second human on this machine) and its hand
    /// swap; `None`: singles (or a team-up run, whose partners are in the lobby).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mate: Option<(Char, usize)>,
    #[serde(default)]
    pub mate_swap: bool,
    /// F28: the run's rules (sets, Offbeat Rules), set before it and kept for every rung.
    /// F29: a run saved without them (or without Mod opponents) met mod characters: it reads them as on.
    #[serde(default = "RunRules::kept", skip_serializing_if = "RunRules::is_kept")]
    pub rules: RunRules,
}

impl Run {
    /// A run from rung `start`, on character `you` (`None`: a disc character drawn now), its first computer player
    /// drawn.
    pub fn new(l: &[Rung], start: usize, you: Option<Char>, games: i32, seed: u64) -> Run {
        let mut d = Dice::new(seed);
        let you = you.unwrap_or_else(|| Char::Disc(d.below(CHARS)));
        let rank = l.get(start).map_or(0, |r| r.rank);
        let mut r = Run { seed, start: rank, rank, you: (you, 0), foe: (Char::Disc(0), 0), games, beaten: Vec::new(), swap: false, pair: None, mate: None, mate_swap: false, rules: RunRules::kept() };
        r.draw_foe(l);
        r
    }

    /// F34: a team-up run from rung `start` of the doubles ladder `l`, `you` the host's pick (for the faces): each
    /// match a pair of the rung's computer players, two characters.
    pub fn team(l: &[Rung], start: usize, you: (usize, usize), games: i32, seed: u64) -> Run {
        let mut r = Run::new(l, start, Some(Char::Disc(you.0)), games, seed);
        (r.you, r.pair) = ((Char::Disc(you.0), you.1), Some((Char::Disc(0), 0)));
        r.draw_foe(l);
        r
    }

    /// F37: a doubles run from rung `start` of the doubles ladder `l`: you (`None`: drawn) and your partner (`None`:
    /// a disc character drawn now, another than yours), each match against a pair of the rung's computer players.
    pub fn doubles(l: &[Rung], start: usize, you: Option<Char>, mate: Option<Char>, games: i32, seed: u64) -> Run {
        let mut r = Run::new(l, start, you, games, seed);
        let mate = mate.unwrap_or_else(|| r.other_char(seed ^ 0x6D61_7465));
        (r.mate, r.pair) = (Some((mate, 0)), Some((Char::Disc(0), 0)));
        r.draw_foe(l);
        r
    }

    /// F37: a disc character other than yours, drawn by `seed` (a Random partner).
    pub(super) fn other_char(&self, seed: u64) -> Char {
        let others: Vec<usize> = (0..CHARS).filter(|&c| Char::Disc(c) != self.you.0).collect();
        Char::Disc(others[Dice::new(seed).below(others.len())])
    }

    /// F37: whether `c` is on your side (you, or your partner in doubles).
    fn ours(&self, c: &Char) -> bool {
        *c == self.you.0 || self.mate.as_ref().is_some_and(|m| m.0 == *c)
    }

    pub fn wins(&self) -> usize {
        self.beaten.len()
    }

    /// The next computer player: one of its rung's, drawn, another character than yours where the rung has one.
    pub(super) fn draw_foe(&mut self, l: &[Rung]) {
        self.draw_foe_styled(l, &partner::team_styles());
    }

    /// [`Self::draw_foe`] with the play styles a doubles team is drawn by (F95: only an allowed pair).
    pub(super) fn draw_foe_styled(&mut self, l: &[Rung], styles: &partner::TeamStyles) {
        let Some(rung) = l.get(rung_of(l, self.rank)) else { return };
        let mut d = Dice::new(self.seed ^ (self.wins() as u64 + 1).wrapping_mul(0x2545_F491_4F6C_DD1D));
        let others: Vec<_> = rung.picks.iter().filter(|p| !self.ours(&p.0)).cloned().collect();
        let from = if others.is_empty() { &rung.picks } else { &others };
        let from = if self.pair.is_some() { self.team_foes(rung, from, styles) } else { from.clone() };
        self.foe = from[d.below(from.len())].clone();
        if self.pair.is_some() {
            self.pair = Some(self.team_partner(l, rung_of(l, self.rank), styles, &mut d));
        }
    }

    /// The match won, by `games` (yours first): a rung up (at the top: another of the top's), the next drawn.
    pub fn won(&mut self, l: &[Rung], games: [i32; 2]) {
        let pair = self.mate.as_ref().and(self.pair.as_ref()).map(|p| p.0.clone());
        self.beaten.push(Beat { rank: self.rank, foe: self.foe.0.clone(), games, pair });
        let at = rung_of(l, self.rank);
        self.rank = l.get(at + 1).or(l.get(at)).map_or(self.rank, |r| r.rank);
        self.draw_foe(l);
    }

    /// The match's two sides: yours (in another costume if the computer player has yours on your character too), then
    /// the computer player's.
    pub fn match_picks(&self) -> [(Char, usize); 2] {
        let mut you = self.you.clone();
        if you == self.foe && matches!(you.0, Char::Disc(_)) {
            you.1 = (you.1 + 1) % COSTUMES;
        }
        [you, self.foe.clone()]
    }

    /// The Ladder card's big 3D players, in card order: you and the computer player, or (a pair run: F34 team-up, F37
    /// doubles) the two computer players.
    pub fn card_picks(&self) -> Vec<(Char, usize)> {
        match (&self.pair, &self.mate) {
            (Some(_), Some(_)) => self.doubles_picks()[2..].to_vec(),
            (Some(p), None) => vec![self.foe.clone(), p.clone()],
            _ => self.match_picks().to_vec(),
        }
    }

    /// F37: a doubles match's four players: you, your partner, then the two computer players; a disc character's
    /// costume that someone before it already wears moves on to the next free one.
    pub fn doubles_picks(&self) -> [(Char, usize); 4] {
        let mate = self.mate.clone().unwrap_or_else(|| self.you.clone());
        let pair = self.pair.clone().unwrap_or_else(|| self.foe.clone());
        // the computer players first: theirs is the rung's, yours the one that gives way
        let mut v = [self.foe.clone(), pair, self.you.clone(), mate];
        for i in 1..4 {
            for _ in 0..COSTUMES {
                if !(matches!(v[i].0, Char::Disc(_)) && v[..i].contains(&v[i])) {
                    break;
                }
                v[i].1 = (v[i].1 + 1) % COSTUMES;
            }
        }
        let [foe, pair, you, mate] = v;
        [you, mate, foe, pair]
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
    /// F37: the doubles run under way and the best doubles run, kept apart from the singles ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doubles_run: Option<Run>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doubles_best: Option<Best>,
}

impl Saved {
    /// F37: the kept run and best of singles or (`doubles`) doubles.
    pub(super) fn of(&self, doubles: bool) -> (Option<Run>, Option<Best>) {
        if doubles { (self.doubles_run.clone(), self.doubles_best) } else { (self.run.clone(), self.best) }
    }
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

/// F114: the kept run and best read again (the cloud save wrote a newer copy).
pub(super) fn reread() {
    load();
}

/// `Effect::GauntletSave`: the run under way (or none) and the best written.
pub(super) fn save(m: &Menu) {
    let s = kept(m, saved());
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

/// What `save` writes over `old`: the pages' run and best as that format's (F37: singles or doubles, each kept apart),
/// or a team-up run's best as the team best.
pub(super) fn kept(m: &Menu, old: Saved) -> Saved {
    let g = &m.gauntlet;
    // F27: a run opened to online is its host's own run (a guest's save is left as it was)
    let own = g.team && m.net.team.own;
    if own && !m.net.hosting {
        return old;
    }
    let s = saved_text(m, old);
    match (g.team && !own, g.doubles) {
        (true, _) => s,
        (false, true) => Saved { doubles_run: g.run.clone(), doubles_best: g.best, ..s },
        (false, false) => Saved { run: g.run.clone(), best: g.best, ..s },
    }
}

/// F34: what `save` keeps: a team-up run's best as the team best, the solo run and best as they were (a team run itself
/// isn't kept: it lives in its lobby).
pub(super) fn saved_text(m: &Menu, old: Saved) -> Saved {
    if m.gauntlet.team && !m.net.team.own { Saved { team: m.gauntlet.best, ..old } } else { old }
}

/// The main menu card's facts: the run under way ("3 wins, next Tier II") and the best run.
pub(super) fn card() -> (Option<String>, Option<String>) {
    let s = saved();
    // F37: no singles run under way but a doubles one: the doubles run and best, said so
    let (r, b, tag) = match (s.run, s.doubles_run) {
        (None, Some(r)) => (Some(r), s.doubles_best, " (doubles)"),
        (r, _) => (r, s.best, ""),
    };
    let run = r.map(|r| format!("{} win{}, next {}{tag}", r.wins(), if r.wins() == 1 { "" } else { "s" }, rank_name(r.rank)));
    let best = b.map(|b| format!("{} win{}{tag}", b.wins, if b.wins == 1 { "" } else { "s" }));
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

/// The Setup page's rows (a team-up run's: its lobby plays doubles); a local run's has [`FORMAT`] above them.
pub(super) const SETUP_ROWS: [&str; 3] = ["Start rank", "Games", "Start"];

/// F37: the local Setup page's first row, Singles / Doubles.
pub(super) const FORMAT: &str = "Format";

/// A Setup row's kind: what it sets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum SetupRow {
    Format,
    Start,
    /// F28: the strip's cells (a local run's): Sets, Games, Offbeat Rules (B858: no handicaps, runs play without).
    Sets,
    Games,
    Rules,
    /// F29: the strip's Mod opponents cell (only with mod characters installed): mod characters on the ladder or not.
    Mods,
    Go,
}

impl SetupRow {
    /// F28: a cell of the Setup page's strip (a local run's Games is one; a team-up run's is a row).
    pub(super) fn in_strip(self) -> bool {
        matches!(self, SetupRow::Sets | SetupRow::Games | SetupRow::Rules | SetupRow::Mods)
    }
}

/// F28: a local run's Setup strip: its cells, in order, with their captions.
pub(super) const STRIP: [(SetupRow, &str); 3] = [(SetupRow::Sets, "Sets"), (SetupRow::Games, "Games"), (SetupRow::Rules, "Offbeat Rules")];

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
    /// The Setup page's picks: the starting rung, your character (`None`: Random; F30: a mod character too), the
    /// games' index in [`GAMES`].
    pub start: usize,
    pub you: Option<Who>,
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
    /// F37: the Setup page's Singles / Doubles (the pages show that format's run and best), and in doubles your
    /// partner as last picked (`None`: Random), its costume and hand swap, and the second human's device (`None`: a
    /// computer partner; not kept: the device joins again on the select).
    pub doubles: bool,
    pub partner: Option<Who>,
    pub partner_costume: usize,
    pub partner_swap: bool,
    pub partner_dev: Option<Dev>,
    /// F28: the Setup page's run rules (a new run takes them), and Play's own First serve while a run's match has its
    /// own in place.
    pub rules: RunRules,
    pub play_serve: Option<u8>,
    /// B832a: the Quit the run? pop-up is up over the Ladder with this choice chosen (the tournament's choices).
    pub quit: Option<usize>,
}

impl Default for Gauntlet {
    fn default() -> Self {
        Gauntlet {
            page: Page::Setup,
            start: 0,
            you: None,
            costume: 0,
            swap: false,
            games: 1,
            run: None,
            best: None,
            over: None,
            playing: false,
            team: false,
            doubles: false,
            partner: None,
            partner_costume: 0,
            partner_swap: false,
            partner_dev: None,
            rules: RunRules::default(),
            play_serve: None,
            quit: None,
        }
    }
}

impl Menu {
    /// The ladder this run climbs: the singles one with this machine's mod characters on it (F30), or a team-up run's
    /// doubles one (disc characters only: every machine in the lobby has those).
    pub(super) fn gauntlet_ladder(&self) -> Vec<Rung> {
        if self.gauntlet.team && self.net.team.own {
            // F27: a run opened to online climbs its own format's ladder, disc characters only (every machine has them)
            ladder_with(&RANKS.lock().unwrap_or_else(|e| e.into_inner()), &[], self.gauntlet.doubles)
        } else if self.gauntlet.team {
            team_rungs()
        } else if self.gauntlet.doubles {
            // F37: a local doubles run climbs the doubles ranks, mod characters on it as in singles
            ladder_with(&RANKS.lock().unwrap_or_else(|e| e.into_inner()), &self.gauntlet_mod_foes(), true)
        } else {
            rungs_with(&self.gauntlet_mod_foes())
        }
    }

    /// F37: the Setup page's rows in order (a team-up run's has no Format row: its lobby plays doubles).
    pub(super) fn gauntlet_setup_rows(&self) -> Vec<(SetupRow, &'static str)> {
        if !self.gauntlet.team {
            // F28: Format, Start rank, the strip (Sets, Games, Offbeat Rules), Start
            let head = [(SetupRow::Format, FORMAT), (SetupRow::Start, SETUP_ROWS[0])];
            return head.into_iter().chain(STRIP).chain(self.gauntlet_mods_cell()).chain([(SetupRow::Go, SETUP_ROWS[2])]).collect();
        }
        let rows = [(SetupRow::Start, SETUP_ROWS[0]), (SetupRow::Games, SETUP_ROWS[1]), (SetupRow::Go, SETUP_ROWS[2])];
        (!self.gauntlet.team).then_some((SetupRow::Format, FORMAT)).into_iter().chain(rows).collect()
    }

    /// F37: the highlighted Setup row's kind.
    pub(super) fn gauntlet_setup_row(&self) -> SetupRow {
        let rows = self.gauntlet_setup_rows();
        rows.get(self.sel).or(rows.last()).map_or(SetupRow::Go, |r| r.0)
    }

    /// F30: the mod characters a Gauntlet computer player can be: this machine's own (no costume packs, which are
    /// their disc character's costumes, and no joke characters, as Random leaves them out), each costume that loads.
    pub(super) fn gauntlet_mods(&self) -> Vec<ModFoe> {
        (0..self.own_mods())
            .filter(|&i| self.mods[i].costume_of.is_none() && !self.mods[i].joke())
            .map(|i| ModFoe { id: self.mods[i].id.clone(), ai_row: self.mods[i].ai_row, costumes: (0..self.mods[i].costumes.len()).filter(|&k| !self.broken.contains(&(i, k))).collect() })
            .filter(|m| !m.costumes.is_empty())
            .collect()
    }

    /// F30: a run's character as the select has it (`None`: a mod character not installed any more).
    pub(super) fn gauntlet_who(&self, c: &Char) -> Option<Who> {
        match c {
            Char::Disc(ch) => (*ch < CHARS).then_some(Who::Disc(*ch)),
            Char::Mod(id) => (0..self.own_mods()).find(|&i| self.mods[i].id == *id && self.mods[i].costume_of.is_none()).map(Who::Mod),
        }
    }

    /// F30: the select's character as a run keeps it (`None`: a mod index out of the list).
    pub(super) fn gauntlet_char(&self, w: Who) -> Option<Char> {
        match w {
            Who::Disc(ch) => Some(Char::Disc(ch)),
            Who::Mod(i) => self.mods.get(i).map(|m| Char::Mod(m.id.clone())),
        }
    }

    /// F30: a run's character's name (a mod character gone: "Removed character").
    pub(super) fn gauntlet_name(&self, c: &Char) -> String {
        match self.gauntlet_who(c) {
            Some(Who::Disc(ch)) => CHAR_NAMES[ch].to_string(),
            Some(Who::Mod(i)) => self.mods[i].name.clone(),
            None => "Removed character".to_string(),
        }
    }

    /// F30: the face a run's character shows (a mod character gone: the first disc character's, never a crash).
    pub(super) fn gauntlet_face(&self, c: &Char) -> Who {
        self.gauntlet_who(c).unwrap_or(Who::Disc(0))
    }

    /// F30: whether a run's mod character and costume can still play (installed, the costume there and loading).
    fn gauntlet_playable(&self, (c, k): &(Char, usize)) -> bool {
        match self.gauntlet_who(c) {
            Some(Who::Mod(i)) => *k < self.mods[i].costumes.len() && !self.broken.contains(&(i, *k)),
            Some(Who::Disc(_)) => true,
            None => false,
        }
    }

    /// F30: a kept run whose mod characters are gone carries on: your character (removed) becomes a disc character
    /// drawn by the run's seed, on its first costume (the next Play opens the select on it to keep or change), and a
    /// costume of yours gone from a mod still installed its first; the next computer player (removed, or its costume
    /// gone) is drawn again from the ladder as it is now.
    pub(super) fn gauntlet_heal(&mut self) {
        let l = self.gauntlet_ladder();
        let gone = |m: &Menu, c: &Char| m.gauntlet_who(c).is_none();
        let Some(r) = self.gauntlet.run.as_ref() else { return };
        let (you_gone, foe_gone) = (gone(self, &r.you.0), !self.gauntlet_playable(&r.foe));
        let you_worn = !you_gone && !self.gauntlet_playable(&r.you);
        // F37: a doubles run's partner and second opponent, the same way
        let mate_gone = r.mate.as_ref().is_some_and(|m| gone(self, &m.0));
        let mate_worn = !mate_gone && r.mate.as_ref().is_some_and(|m| !self.gauntlet_playable(m));
        let pair_gone = r.mate.is_some() && r.pair.as_ref().is_some_and(|p| !self.gauntlet_playable(p));
        let Some(r) = self.gauntlet.run.as_mut() else { return };
        if you_gone {
            r.you = (Char::Disc(Dice::new(r.seed).below(CHARS)), 0);
        } else if you_worn {
            r.you.1 = 0;
        }
        if mate_gone {
            r.mate = Some((r.other_char(r.seed ^ 0x6D61_7465), 0));
        } else if mate_worn && let Some(m) = r.mate.as_mut() {
            m.1 = 0;
        }
        let clash = |r: &Run| r.ours(&r.foe.0) || r.mate.is_some() && r.pair.as_ref().is_some_and(|p| r.ours(&p.0));
        if foe_gone || pair_gone || (you_gone || mate_gone) && clash(r) {
            r.draw_foe(&l);
        }
    }
}

mod climb;
mod draw;
mod mod_foes;
mod partner;
mod quit;
mod run_rules;
mod step;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_doubles;
#[cfg(test)]
mod tests_mods;
#[cfg(test)]
mod tests_quit;
#[cfg(test)]
mod tests_mod_foes;
#[cfg(test)]
mod tests_rules;
#[cfg(test)]
mod tests_next;
#[cfg(test)]
mod tests_play;
#[cfg(test)]
mod tests_rung_play;
#[cfg(test)]
mod tests_focus;
#[cfg(test)]
mod tests_teams;
#[cfg(test)]
mod tests_bleed;

pub(super) use draw::{layout, picture};
pub(super) use run_rules::RunRules;
pub(super) use run_rules::markers_off;
pub(super) use step::{faces, sample};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, load);
}

// ---- the pages laid out: wide, the list beside its panel; narrow, the panel alone (scaled, never stretched) ----

