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

impl Menu {
    /// The main menu's Gauntlet: the kept run's Ladder, else the Setup page.
    pub(super) fn gauntlet_open(&mut self, out: &mut Vec<Effect>) {
        let s = saved();
        if self.gauntlet.run.is_none() {
            self.gauntlet.run = s.run;
        }
        self.gauntlet.best = self.gauntlet.best.or(s.best);
        self.gauntlet.page = if self.gauntlet.run.is_some() { Page::Ladder } else { Page::Setup };
        self.go(Screen::Gauntlet, out);
    }

    fn gauntlet_home(&mut self, out: &mut Vec<Effect>, sound: u8) {
        (self.screen, self.sel) = (Screen::Main, self.main_at(home::Row::Gauntlet));
        out.push(Effect::Sound(sound));
    }

    pub(super) fn gauntlet_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        // F34: a team-up run's pages answer to the lobby (only the host moves them)
        if self.gauntlet.team && self.team_gauntlet_step(k, out) {
            return;
        }
        match self.gauntlet.page {
            Page::Setup => self.gauntlet_setup_step(k, out),
            Page::Ladder => {
                super::step_rows(Press { up: k.up || k.left, down: k.down || k.right, ..default() }, 2, &mut self.sel, out);
                if k.back {
                    // the run stays kept: Gauntlet goes on from here
                    self.gauntlet_home(out, 1);
                } else if k.ok && self.sel == 0 {
                    self.gauntlet_rung_pick(out);
                } else if k.ok {
                    self.gauntlet_end(None, out);
                }
            }
            Page::Over => {
                super::step_rows(Press { up: k.up || k.left, down: k.down || k.right, ..default() }, 3, &mut self.sel, out);
                if k.back || k.ok && self.sel == 2 {
                    self.gauntlet.over = None;
                    self.gauntlet_home(out, if k.ok { 2 } else { 1 });
                } else if k.ok && self.sel == 0 {
                    // the same start, character and length again
                    self.gauntlet_begin(out);
                } else if k.ok {
                    self.gauntlet.page = Page::Setup;
                    self.go(Screen::Gauntlet, out);
                }
            }
        }
    }

    fn gauntlet_setup_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        super::step_rows(k, SETUP_ROWS.len(), &mut self.sel, out);
        if k.back {
            return self.gauntlet_home(out, 1);
        }
        let n = self.gauntlet.ladder().len().max(1);
        let g = &mut self.gauntlet;
        // ←→ (✕ or a tap: the next) change a row's value; ✕ on Start starts
        let step = if k.left { -1 } else if k.right || k.ok && self.sel < 2 { 1 } else { 0 };
        if step != 0 && self.sel < 2 {
            let turn = |v: usize, n: usize| ((v + n) as i64 + step).rem_euclid(n as i64) as usize;
            match self.sel {
                0 => g.start = turn(g.start.min(n - 1), n),
                _ => g.games = turn(g.games, GAMES.len()),
            }
            out.push(Effect::Sound(0));
        } else if k.ok {
            // F22: the player is picked on the normal roster
            self.contest_gauntlet(out);
        }
    }

    /// The roster's pick made: a new run from the Setup page, or (a run under way) this rung's match on it.
    pub(super) fn gauntlet_begin_picked(&mut self, out: &mut Vec<Effect>) {
        if self.gauntlet.run.is_some() {
            return self.gauntlet_rung_picked(out);
        }
        self.gauntlet_begin(out);
    }

    /// F26: Play on the Ladder: the normal character select on the run's latest pick (keep it or change it), the
    /// opponent this rung's computer player, locked.
    fn gauntlet_rung_pick(&mut self, out: &mut Vec<Effect>) {
        let Some(r) = self.gauntlet.run.as_ref() else { return };
        let (you, swap, foe) = (r.you, r.swap, r.foe);
        (self.gauntlet.you, self.gauntlet.costume, self.gauntlet.swap) = (Some(you.0), you.1, swap);
        self.contest_gauntlet(out);
        let cursor = GRID.iter().position(|g| g.0 == foe.0).unwrap_or(0);
        self.players[1] = Player { cursor, costume: foe.1, ready: true, ..default() };
    }

    /// F26: this rung's pick readied: the run keeps it (Random: drawn now), the computer player drawn again if it was
    /// on your new character, the run saved, the match launched.
    fn gauntlet_rung_picked(&mut self, out: &mut Vec<Effect>) {
        let g = &mut self.gauntlet;
        let Some(r) = g.run.as_mut() else { return };
        let ch = g.you.unwrap_or_else(|| Dice::new(dice()).below(CHARS));
        r.you = (ch, if g.you.is_some() { g.costume } else { 0 });
        r.swap = g.swap;
        if r.foe.0 == ch {
            r.draw_foe(&rungs());
        }
        out.push(Effect::GauntletSave);
        self.gauntlet_launch(out);
    }

    /// F22: the roster strip's cells for a Gauntlet run.
    pub(super) fn gauntlet_strip_rows(&self) -> Vec<(&'static str, String)> {
        let l = rungs();
        let g = &self.gauntlet;
        let top = l.last().map_or("-".to_string(), |r| rank_name(r.rank).to_string());
        vec![
            ("FORMAT", "Singles ladder".into()),
            ("START RANK", value(self, &l, 0)),
            ("GAMES", value(self, &l, 1)),
            ("OPPONENTS", format!("{} rungs to {top}", l.len().saturating_sub(g.start))),
            ("RULE", "One loss ends the run".into()),
            ("BEST", best_line(g.best.as_ref()).trim_start_matches("Best run: ").to_string()),
        ]
    }

    /// A new run from the Setup page's picks: its Ladder up.
    pub(super) fn gauntlet_begin(&mut self, out: &mut Vec<Effect>) {
        let g = &mut self.gauntlet;
        let games = GAMES[g.games.min(GAMES.len() - 1)];
        // F34: a team-up run's rungs are computer pairs
        let mut run = if g.team { Run::team(&g.ladder(), g.start, (g.you.unwrap_or(0), g.costume), games, dice()) } else { Run::new(&g.ladder(), g.start, g.you, games, dice()) };
        // B794: your costume (a drawn character starts on its first) and hand
        if g.you.is_some() {
            run.you.1 = g.costume;
        }
        run.swap = g.swap;
        g.run = Some(run);
        (g.over, g.page) = (None, Page::Ladder);
        self.go(Screen::Gauntlet, out);
        out.push(Effect::GauntletSave);
    }

    /// The run over: lost by `lost` (yours first), or given up (`None`); the best kept if it beat it.
    pub(super) fn gauntlet_end(&mut self, lost: Option<[i32; 2]>, out: &mut Vec<Effect>) {
        let g = &mut self.gauntlet;
        let Some(run) = g.run.take() else { return };
        // Try again and New start rank begin from this run's picks (a resumed run's too)
        (g.start, g.you, g.costume, g.swap) = (rung_of(&g.ladder(), run.start), Some(run.you.0), run.you.1, run.swap);
        g.games = GAMES.iter().position(|&n| n == run.games).unwrap_or(g.games);
        let b = Best::of(&run, lost.is_some());
        let new_best = b.beats(g.best.as_ref());
        if new_best {
            g.best = Some(b);
        }
        (g.over, g.page) = (Some(Over { run, lost, new_best }), Page::Over);
        self.sel = 0;
        out.extend([Effect::Sound(2), Effect::GauntletSave]);
    }

    /// The next match: you on 1P's controller against the computer player, a random court, one set.
    fn gauntlet_launch(&mut self, out: &mut Vec<Effect>) {
        let Some(r) = self.gauntlet.run.as_ref() else { return };
        let picks = r.match_picks();
        (self.doubles, self.rematch, self.bots) = (false, false, [false; 4]);
        self.players = [Player::default(); 4];
        for (p, &(ch, costume)) in picks.iter().enumerate() {
            let cursor = GRID.iter().position(|g| g.0 == ch).unwrap_or(0);
            self.players[p] = Player { cursor, costume, ready: true, ..default() };
        }
        self.players[0].swap = r.swap;
        self.seats = [Some(self.p1.unwrap_or(Dev::Keys)), None, None, None];
        (self.court, self.sets, self.games) = (COURTS, 0, r.games);
        self.roll = dice();
        if self.umpire as usize > UMPIRES {
            self.umpire = UMPIRES as u8;
        }
        self.gauntlet.playing = true;
        self.screen = Screen::Playing;
        out.extend([Effect::Sound(2), Effect::Launch]);
    }

    /// At the launch: a run's match starts with no earlier result waiting.
    pub(super) fn gauntlet_flags(&self, a: Vec<String>) -> Vec<String> {
        if self.gauntlet.playing {
            save_game::clear_result();
        }
        a
    }

    /// Every frame (`after_result`): back from a run's match, its result taken: a win is a rung up and the Ladder, a
    /// loss the Run over page; a match left before its end ends the run too, as given up (no replaying a match that was
    /// going badly). `true`: it was a run's match.
    pub(super) fn gauntlet_frame(&mut self, out: &mut Vec<Effect>) -> bool {
        if !self.gauntlet.playing || matches!(self.screen, Screen::Playing | Screen::Gauntlet) {
            return false;
        }
        self.gauntlet.playing = false;
        // the result screen's choice: the run goes on from its own pages whatever it was
        crate::play::match_stats::next::take();
        (self.screen, self.gauntlet.page, self.sel) = (Screen::Gauntlet, Page::Ladder, 0);
        match save_game::take_result() {
            Some(r) => self.gauntlet_record(r.winner, [r.games[0].iter().sum(), r.games[1].iter().sum()], out),
            None => self.gauntlet_end(None, out),
        }
        true
    }

    /// A run's match ended: side `winner` won (0: yours), by `games` (each side's).
    pub(super) fn gauntlet_record(&mut self, winner: usize, games: [i32; 2], out: &mut Vec<Effect>) {
        if winner != 0 {
            return self.gauntlet_end(Some(games), out);
        }
        let l = self.gauntlet.ladder();
        let Some(r) = self.gauntlet.run.as_mut() else { return };
        r.won(&l, games);
        (self.gauntlet.page, self.sel) = (Page::Ladder, 0);
        out.push(Effect::GauntletSave);
    }

    pub(super) fn gauntlet_legend(&self) -> Vec<(super::legend::Act, &'static str)> {
        use super::legend::Act as L;
        match self.gauntlet.page {
            Page::Setup if self.sel < 2 => vec![(L::UpDown, "Move"), (L::LeftRight, "Change"), (L::Back, "Back")],
            Page::Setup => vec![(L::UpDown, "Move"), (L::Ok, "Start"), (L::Back, "Back")],
            Page::Ladder if self.gauntlet.team => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Give up")],
            Page::Over if self.gauntlet.team => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Lobby")],
            Page::Ladder => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Save & quit")],
            Page::Over => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Main menu")],
        }
    }
}

/// The faces Gauntlet's pages show: yours and the next computer player's, or the run's that ended.
pub(super) fn faces(m: &Menu) -> Vec<Who> {
    let g = &m.gauntlet;
    let r = match g.page {
        Page::Over => g.over.as_ref().map(|o| &o.run),
        _ => g.run.as_ref(),
    };
    let mut v: Vec<usize> = r.map(|r| [r.you.0, r.foe.0].into_iter().chain(r.pair.map(|p| p.0)).collect()).unwrap_or_default();
    if g.page == Page::Setup {
        v.extend(g.you);
    }
    v.into_iter().map(Who::Disc).collect()
}

/// `HST_MENU=gauntlet-…` shots: `-setup`, `-ladder` (three wins in), `-over` (lost the fourth, a new best).
pub(super) fn sample(m: &mut Menu, screen: &str) {
    let mut l = rungs();
    if l.len() < 6 {
        // no disc table (a test): a ladder of five ranks
        l = (0..5u8).map(|r| Rung { rank: r * 2, picks: vec![(r as usize * 2, 0), (r as usize * 2 + 1, 5)] }).collect();
    }
    let g = &mut m.gauntlet;
    (g.start, g.you, g.games) = (2.min(l.len() - 1), Some(6), 1);
    if screen == "gauntlet-setup" || screen == "gauntlet-roster" {
        g.best = Some(Best { wins: 5, start: l[0].rank, top: l[5.min(l.len() - 1)].rank });
        if screen == "gauntlet-roster" {
            m.contest_gauntlet(&mut Vec::new());
        }
        return;
    }
    let mut r = Run::new(&l, 2, Some(6), 4, 11);
    for score in [[4, 2], [4, 3], [5, 3]] {
        r.won(&l, score);
    }
    g.best = Some(Best { wins: 2, start: l[0].rank, top: l[2].rank });
    if screen == "gauntlet-over" {
        let b = Best::of(&r, true);
        (g.best, g.over, g.page) = (Some(b), Some(Over { run: r, lost: Some([2, 4]), new_best: true }), Page::Over);
    } else {
        (g.run, g.page) = (Some(r), Page::Ladder);
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, load);
}

// ---- the pages laid out: wide, the list beside its panel; narrow, the panel alone (scaled, never stretched) ----

/// The next match's glow and a beaten rung's ink.
const GLOW: [f32; 3] = [128.0, 116.0, 50.0];
const DONE: [f32; 3] = [70.0, 100.0, 70.0];

pub(super) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    super::arena::over_wall(d, m.grid.view, 0.0, &super::arena::DUSK, |d| d.frame(12, super::WALL));
    let (top, foot) = home::span(&m.grid);
    let mut area = [m.grid.view[0] + 20.0, top, m.grid.view[2] - m.grid.view[0] - 40.0, foot - top];
    let l = m.gauntlet.ladder();
    // F25: the ladder as medals up the right edge under the trophy, the rung you're on in gold
    if area[2] > 480.0 && !l.is_empty() {
        let g = &m.gauntlet;
        let at = g.run.as_ref().and_then(|r| l.iter().position(|x| x.rank == r.rank)).unwrap_or(g.start).min(l.len() - 1);
        let labels: Vec<String> = (1..=l.len()).map(|k| k.to_string()).collect();
        super::arena::medals(d, [area[0] + area[2] - 52.0, area[1] + 4.0, 52.0, area[3] - 8.0], "LADDER", &labels, at, at);
        area[2] -= 66.0;
    }
    match m.gauntlet.page {
        Page::Setup => setup(d, m, &l, area, hand_x),
        Page::Ladder => ladder_page(d, m, &l, area, hand_x),
        Page::Over => over(d, m, &l, area, hand_x),
    }
}

/// The main menu's Gauntlet picture: a staircase of ranks climbing to the right, the lowest to the highest.
pub(super) fn picture(d: &mut Draw, [x, y, w, h]: [f32; 4]) {
    let l = rungs();
    let names: Vec<&str> = if l.len() >= 2 { [0, l.len() / 3, 2 * l.len() / 3, l.len() - 1].iter().map(|&i| rank_name(l[i].rank)).collect() } else { vec!["Lv 5", "Tier II", "Master", "King"] };
    let n = names.len() as f32;
    let room = h - 37.0 - 14.0;
    let sw = ((w - 40.0) / n).min(130.0);
    let x0 = x + (w - sw * n) / 2.0;
    for (k, name) in names.iter().enumerate() {
        let sh = room * (k as f32 + 1.0) / n;
        let r = [x0 + sw * k as f32, y + 10.0 + room - sh, sw - 6.0, sh];
        d.box3(r, 8.0, [Some(INK), Some(WHITE), Some(if k + 1 == names.len() { ON } else { OFF })], 128.0);
        d.label(name, r[0] + r[2] / 2.0, r[1] + 6.0, 13.0, r[2] - 8.0, if k + 1 == names.len() { INK } else { WHITE });
    }
}

/// A row's value in words on the Setup page.
fn value(m: &Menu, l: &[Rung], i: usize) -> String {
    let g = &m.gauntlet;
    match i {
        0 => l.get(g.start.min(l.len().saturating_sub(1))).map_or("-".into(), |r| rank_name(r.rank).to_string()),
        _ => format!("{} (one set)", GAMES[g.games.min(GAMES.len() - 1)]),
    }
}

/// A pill with its words, chosen or not; its hit row `i`, and the hand by it when chosen.
fn pill(d: &mut Draw, rect: [f32; 4], words: &str, on: bool, i: usize, hand_x: f32) {
    d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
    d.label(words, rect[0] + rect[2] / 2.0, rect[1] + (rect[3] - 15.0) / 2.0, 15.0, rect[2] - 14.0, if on { INK } else { WHITE });
    d.hit(rect, pointer::Act::Row(i, pointer::OK));
    if on {
        d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [rect[0] - 52.0 + hand_x, rect[1] + rect[3] / 2.0 - 16.0, 64.0, 32.0], WHITE, 128.0);
    }
}

fn wins(n: usize) -> String {
    format!("{n} win{}", if n == 1 { "" } else { "s" })
}

/// The best run's line.
fn best_line(b: Option<&Best>) -> String {
    b.map_or("Best run: none yet".into(), |b| format!("Best run: {} from {}, reached {}", wins(b.wins), rank_name(b.start), rank_name(b.top)))
}

/// The ladder drawn in `[x, y, w, h]`, top rank at the top: `mark` the rung that glows (the start pick or the next
/// match), `from` the run's start, `beaten` the ranks won.
fn rungs_drawn(d: &mut Draw, l: &[Rung], mark: usize, from: Option<u8>, beaten: &[Beat], [x, y, w, h]: [f32; 4]) {
    if l.is_empty() {
        return;
    }
    let pitch = (h / l.len() as f32).min(24.0);
    let rh = pitch - 3.0;
    let y0 = y + (h - pitch * l.len() as f32) / 2.0;
    for (i, r) in l.iter().enumerate().rev() {
        let ry = y0 + pitch * (l.len() - 1 - i) as f32;
        let won = beaten.iter().filter(|b| b.rank == r.rank).count();
        let below = from.is_some_and(|f| r.rank < f);
        let fill = if i == mark { GLOW } else if won > 0 { DONE } else if below { [40.0, 40.0, 46.0] } else { OFF };
        d.box3([x, ry, w, rh], rh / 2.0, [Some(INK), Some(if i == mark { WHITE } else { [70.0; 3] }), Some(fill)], 128.0);
        let ink = if i == mark { INK } else if below { [70.0; 3] } else { WHITE };
        fit_text(d, rank_name(r.rank), x + 12.0, ry + (rh - 13.0) / 2.0, 13.0, w * 0.6, ink);
        let tag = match won {
            0 if i == mark && from.is_some() => "NEXT".to_string(),
            0 => String::new(),
            1 => "WON".to_string(),
            n => format!("WON x{n}"),
        };
        if !tag.is_empty() {
            let tw = d.width(&tag, 11.0);
            d.text(&tag, x + w - 12.0 - tw, ry + (rh - 11.0) / 2.0, 11.0, ink);
        }
    }
}

/// The start-rank pick: Start rank, Character, Games, Start; beside them the ladder with the start glowing.
fn setup(d: &mut Draw, m: &Menu, l: &[Rung], [x, y, w, h]: [f32; 4], hand_x: f32) {
    let wide = w >= 520.0;
    let lw = if wide { (w * 0.5).min(340.0) } else { w.min(400.0) };
    let lx = if wide { x + 50.0 } else { x + (w - lw) / 2.0 };
    d.outlined(|d| d.text("Gauntlet", lx, y, 24.0, WHITE));
    let words = "Computer players one after another, each win a rank up the ladder. One loss ends the run.";
    para(d, words, lx, y + 32.0, lw, 13.0, 3, WHITE);
    for (i, name) in SETUP_ROWS.iter().enumerate() {
        let on = i == m.sel;
        let ry = y + 84.0 + 44.0 * i as f32;
        let rect = [lx, ry, lw, 36.0];
        if i == 2 {
            pill(d, [lx, ry + 8.0, lw, 40.0], "Choose your player  >", on, i, hand_x);
            continue;
        }
        d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
        fit_text(d, &name.to_uppercase(), lx + 16.0, ry + 10.0, 13.0, lw * 0.4, if on { INK } else { [100.0; 3] });
        let v = format!("<  {}  >", value(m, l, i));
        let vw = d.width(&v, 15.0).min(lw * 0.56);
        fit_text(d, &v, lx + lw - 16.0 - vw, ry + 9.0, 15.0, lw * 0.56, if on { INK } else { WHITE });
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
        if on {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [lx - 60.0 + hand_x, ry + 2.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
    d.outlined(|d| fit_text(d, &best_line(m.gauntlet.best.as_ref()), lx, y + h - 18.0, 13.0, lw, GOLD));
    if wide {
        let px = lx + lw + 40.0;
        let pw = (x + w - px).min(260.0);
        if pw >= 140.0 {
            d.outlined(|d| d.text("The ladder", px, y, 18.0, WHITE));
            rungs_drawn(d, l, m.gauntlet.start.min(l.len().saturating_sub(1)), None, &[], [px, y + 28.0, pw, h - 28.0]);
        }
    }
}

/// Between matches: the ladder (the run's start up to the top, the won rungs, the next glowing) beside the next match
/// (you against the computer player, its rank), the wins so far, the last win, the best; Play or Give up.
fn ladder_page(d: &mut Draw, m: &Menu, l: &[Rung], [x, y, w, h]: [f32; 4], hand_x: f32) {
    let Some(r) = m.gauntlet.run.as_ref() else { return };
    let wide = w >= 520.0;
    let cw = if wide { (w * 0.52).min(360.0) } else { w.min(400.0) };
    let cx = if wide { x + w - cw - 30.0 } else { x + (w - cw) / 2.0 };
    if wide {
        let lw = (cx - 40.0 - (x + 30.0)).min(240.0);
        if lw >= 120.0 {
            d.outlined(|d| d.text("The ladder", x + 30.0, y, 18.0, WHITE));
            rungs_drawn(d, l, rung_of(l, r.rank), Some(r.start), &r.beaten, [x + 30.0, y + 28.0, lw, h - 28.0]);
        }
    }
    let ch = h - 60.0;
    d.box3([cx, y, cw, ch], 14.0, [Some(INK), Some(GOLD), Some(PAPER)], 122.0);
    let head = if r.pair.is_some() { format!("MATCH {} - YOUR TEAM AGAINST", r.wins() + 1) } else { format!("MATCH {}", r.wins() + 1) };
    d.label(&head, cx + cw / 2.0, y + 12.0, 12.0, cw - 30.0, MUTED);
    let [you, foe] = r.match_picks();
    // F25: you and the computer player big in 3D with your grades, the lines kept under them
    let card_h = (ch - 32.0 - 4.0 * 19.0 - 10.0).max(140.0);
    let bw = (cw - 60.0) / 2.0;
    // F34: a team-up run's next match is its two computer players, your team named over them
    let cards = match r.pair {
        Some(p) => [(foe.0, format!("COM - {}", rank_name(r.rank))), (p.0, format!("COM - {}", rank_name(r.rank)))],
        None => [(you.0, "You".to_string()), (foe.0, format!("COM - {}", rank_name(r.rank)))],
    };
    for (k, (who, words)) in cards.into_iter().enumerate() {
        super::clubhouse::big_card(d, k, Who::Disc(who), &words, [cx + 14.0 + (bw + 32.0) * k as f32, y + 30.0, bw, card_h]);
    }
    let vs = if r.pair.is_some() { "&" } else { "vs" };
    d.label(vs, cx + cw / 2.0, y + 30.0 + card_h * 0.3, 20.0, 40.0, INK);

    let mut ly = y + 38.0 + card_h;
    let mut line = |d: &mut Draw, s: &str, rgb: [f32; 3]| {
        d.label(s, cx + cw / 2.0, ly, 13.0, cw - 30.0, rgb);
        ly += 19.0;
    };
    line(d, &format!("{} so far, started at {}", wins(r.wins()), rank_name(r.start)), INK);
    if let Some(b) = r.beaten.last() {
        line(d, &format!("Last: beat {} ({}) {}-{}", CHAR_NAMES[b.foe], rank_name(b.rank), b.games[0], b.games[1]), MUTED);
    }
    if l.last().is_some_and(|t| t.rank == r.rank) && r.wins() > 0 && r.beaten.last().is_some_and(|b| b.rank == r.rank) {
        line(d, "Top of the ladder: every win from here stays at the top", MUTED);
    }
    line(d, &best_line(m.gauntlet.best.as_ref()), MUTED);
    let pw = (cw - 40.0) / 2.0;
    for (i, words) in ["Play", "Give up"].into_iter().enumerate() {
        pill(d, [cx + 10.0 + (pw + 20.0) * i as f32, y + ch + 16.0, pw, 36.0], words, i == m.sel, i, hand_x);
    }
}

/// Run over: who ended it and by what, the wins and the rank reached, the best run (New best!); Try again, New start
/// rank, Main menu.
fn over(d: &mut Draw, m: &Menu, l: &[Rung], [x, y, w, h]: [f32; 4], hand_x: f32) {
    let Some(o) = m.gauntlet.over.as_ref() else { return };
    let r = &o.run;
    let bw = w.min(440.0);
    let bx = x + (w - bw) / 2.0;
    let bh = h.min(330.0);
    let by = y + (h - bh) / 2.0;
    d.box3([bx, by, bw, bh], 16.0, [Some(INK), Some(GOLD), Some(PAPER)], 122.0);
    let mid = x + w / 2.0;
    d.label("Run over", mid, by + 12.0, 32.0, bw - 30.0, INK);
    face_frame(d, (Tex::Face(Who::Disc(r.foe.0)), [0.0, 0.0, 64.0, 64.0]), mid, by + 82.0, 44.0, WHITE);
    let ended = match o.lost {
        Some(g) => format!("Lost to {} ({}) {}-{}", CHAR_NAMES[r.foe.0], rank_name(r.rank), g[0], g[1]),
        None => format!("Given up or left against {} ({})", CHAR_NAMES[r.foe.0], rank_name(r.rank)),
    };
    d.label(&ended, mid, by + 112.0, 16.0, bw - 30.0, INK);
    d.label(&wins(r.wins()), mid, by + 136.0, 28.0, bw - 30.0, INK);
    let steps = rung_of(l, r.rank).saturating_sub(rung_of(l, r.start));
    d.label(&format!("From {} to {}: {} rank{} up", rank_name(r.start), rank_name(r.rank), steps, if steps == 1 { "" } else { "s" }), mid, by + 170.0, 13.0, bw - 30.0, MUTED);
    if o.new_best {
        d.outlined(|d| d.label("New best!", mid, by + 192.0, 20.0, bw - 30.0, GOLD));
    } else {
        d.label(&best_line(m.gauntlet.best.as_ref()), mid, by + 196.0, 13.0, bw - 30.0, MUTED);
    }
    let pw = (bw - 64.0) / 3.0;
    let last = if m.gauntlet.team { "Lobby" } else { "Main menu" };
    for (i, words) in ["Try again", "New start rank", last].into_iter().enumerate() {
        pill(d, [bx + 16.0 + (pw + 16.0) * i as f32, by + bh - 50.0, pw, 32.0], words, i == m.sel, i, hand_x);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ranks by row as on the disc's AI table, for a small made-up ladder: each character's costumes 0–3 at rank
    /// `ch`, 5–8 at `ch + 1`, 4 and 9 at `ch + 2`.
    fn ranks() -> Vec<u8> {
        let mut v = vec![0u8; 14 * 6];
        for ch in 0..14 {
            v[ch] = ch as u8;
            v[14 + ch] = ch as u8 + 1;
            v[42 + ch] = ch as u8 + 2;
        }
        v
    }

    fn press(f: impl FnOnce(&mut Press)) -> Press {
        let mut p = Press::default();
        f(&mut p);
        p
    }

    #[test]
    fn the_ladder_has_a_rung_per_rank_lowest_first() {
        let l = ladder(&ranks());
        assert_eq!(l.iter().map(|r| r.rank).collect::<Vec<_>>(), (0..16).collect::<Vec<u8>>());
        assert_eq!(l[0].picks, [(0, 0), (0, 1), (0, 2), (0, 3)]);
        assert!(l[15].picks.iter().all(|p| p.0 == 13 && (p.1 == 4 || p.1 == 9)));
    }

    #[test]
    fn each_win_is_a_rank_up_and_the_top_stays_the_top() {
        let l = ladder(&ranks());
        let mut r = Run::new(&l, 13, Some(0), 4, 3);
        assert_eq!((r.start, r.rank, r.you), (13, 13, (0, 0)));
        assert!(l[13].picks.contains(&r.foe) && r.foe.0 != 0);
        r.won(&l, [4, 1]);
        assert_eq!((r.rank, r.wins()), (14, 1));
        assert!(l[14].picks.contains(&r.foe));
        r.won(&l, [4, 2]);
        r.won(&l, [5, 3]);
        assert_eq!((r.rank, r.wins()), (15, 3), "past the top: the top again");
        assert_eq!(r.beaten.iter().map(|b| b.rank).collect::<Vec<_>>(), [13, 14, 15]);
    }

    #[test]
    fn your_character_on_the_same_costume_changes_costume() {
        let l = ladder(&ranks());
        // rank 0 is only character 0's: you on character 0 meet yourself
        let mut r = Run::new(&l, 0, Some(0), 4, 9);
        assert_eq!(r.foe.0, 0);
        r.foe = (0, 0);
        assert_eq!(r.match_picks(), [(0, 1), (0, 0)]);
        r.foe = (0, 2);
        assert_eq!(r.match_picks(), [(0, 0), (0, 2)]);
    }

    #[test]
    fn best_is_most_wins_then_highest_rank() {
        let b = |wins, top| Best { wins, start: 0, top };
        assert!(b(3, 2).beats(None));
        assert!(b(3, 2).beats(Some(&b(2, 9))));
        assert!(b(3, 4).beats(Some(&b(3, 2))));
        assert!(!b(3, 2).beats(Some(&b(3, 2))));
    }

    #[test]
    fn team_run_draws_a_pair() {
        // F34: a team-up run's rung is two computer players of the same rank, two characters where the rung has them;
        // the first is drawn as a solo run's
        let l = vec![Rung { rank: 0, picks: vec![(0, 0), (1, 0), (2, 1)] }, Rung { rank: 3, picks: vec![(4, 2), (5, 0), (6, 3)] }];
        for seed in 0..20 {
            let solo = Run::new(&l, 1, Some(4), 4, seed);
            let mut r = Run::team(&l, 1, (4, 2), 4, seed);
            assert_eq!((r.foe, r.you), (solo.foe, (4, 2)));
            let pair = r.pair.unwrap();
            assert!(pair.0 != r.foe.0 && pair.0 != 4 && l[1].picks.contains(&pair), "{seed}: {r:?}");
            r.won(&l, [4, 1]);
            assert!(r.pair.is_some_and(|p| p.0 != r.foe.0));
        }
    }

    #[test]
    fn saved_text_round_trips() {
        let l = ladder(&ranks());
        let mut r = Run::new(&l, 2, None, 6, 5);
        r.won(&l, [6, 4]);
        let s = Saved { run: Some(r), best: Some(Best { wins: 7, start: 1, top: 8 }), team: None };
        let back: Saved = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
    }

    /// The main menu's Gauntlet row to a run: the setup page, a start rank picked, a match launched against the start
    /// rank's computer player; a win, a rank up; a loss, the Run over page with the best kept.
    #[test]
    fn main_menu_to_a_run_and_its_end() {
        set_ranks(&ranks());
        let ok = press(|p| p.ok = true);
        let mut m = Menu::default();
        m.sel = m.main_at(home::Row::Gauntlet);
        m.step(Dev::Keys, ok);
        assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Setup));
        m.step(Dev::Keys, press(|p| p.right = true)); // start one rank up
        m.step(Dev::Keys, press(|p| p.up = true)); // wraps to Choose your player
        assert_eq!(m.sel, 2);
        // F22: the character select, the opponent a locked Random card; 1P on Ashley, ready: the run starts
        m.gauntlet.you = Some(0);
        m.step(Dev::Keys, ok);
        assert_eq!((m.screen, m.players[0].char(), m.players[1].random && m.players[1].ready), (Screen::Chars, 0, true));
        let out = m.step(Dev::Keys, ok);
        assert!(out.contains(&Effect::GauntletSave));
        let r = m.gauntlet.run.clone().expect("a run");
        assert_eq!((r.start, r.you.0, r.games, m.gauntlet.page), (1, 0, 4, Page::Ladder));
        m.step(Dev::Keys, ok); // Play: the character select on the run's pick, the opponent locked on its own
        assert_eq!((m.screen, m.players[0].char(), m.players[1].char(), m.players[1].ready), (Screen::Chars, 0, r.foe.0, true));
        let out = m.step(Dev::Keys, ok);
        assert!(out.contains(&Effect::Launch));
        assert_eq!((m.screen, m.doubles, m.seats[0], m.seats[1], m.games, m.sets), (Screen::Playing, false, Some(Dev::Keys), None, 4, 0));
        assert_eq!([m.players[0].char(), m.players[1].char()], [r.you.0, r.foe.0]);
        assert_eq!(m.players[1].costume, r.foe.1);
        // back from the match, won
        m.screen = Screen::Main;
        m.gauntlet.playing = false;
        let mut out = Vec::new();
        m.gauntlet_record(0, [4, 2], &mut out);
        let r = m.gauntlet.run.clone().expect("still on");
        assert_eq!((r.rank, r.wins(), m.gauntlet.page), (2, 1, Page::Ladder));
        // lost: run over, best kept
        m.gauntlet_record(1, [1, 4], &mut out);
        assert_eq!((m.gauntlet.page, m.gauntlet.run.is_none()), (Page::Over, true));
        let o = m.gauntlet.over.as_ref().unwrap();
        assert_eq!((o.lost, o.new_best, o.run.wins()), (Some([1, 4]), true, 1));
        assert_eq!(m.gauntlet.best, Some(Best { wins: 1, start: 1, top: 2 }));
        // Try again: the same start
        m.screen = Screen::Gauntlet;
        m.step(Dev::Keys, ok);
        assert_eq!((m.gauntlet.page, m.gauntlet.run.as_ref().map(|r| (r.start, r.wins()))), (Page::Ladder, Some((1, 0))));
        // Back keeps the run; Gauntlet opens on its Ladder again
        m.step(Dev::Keys, press(|p| p.back = true));
        assert_eq!((m.screen, m.sel), (Screen::Main, m.main_at(home::Row::Gauntlet)));
        assert!(m.gauntlet.run.is_some());
        m.step(Dev::Keys, ok);
        assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Ladder));
    }

    /// A run kept from an earlier session: Try again repeats its start, character and length, not the Setup defaults;
    /// a match left before its end ends the run as given up, the best reaching only the ranks played.
    #[test]
    fn a_resumed_run_tries_again_from_its_own_start_and_a_left_match_ends_it() {
        set_ranks(&ranks());
        let l = ladder(&ranks());
        let mut m = Menu::default();
        let mut r = Run::new(&l, 5, Some(3), 6, 2);
        r.won(&l, [6, 2]);
        m.gauntlet.run = Some(r);
        let mut out = Vec::new();
        m.gauntlet_open(&mut out);
        m.gauntlet_launch(&mut out);
        m.screen = Screen::Main;
        assert!(m.gauntlet_frame(&mut out));
        let o = m.gauntlet.over.as_ref().expect("left: over");
        assert_eq!((o.lost, m.gauntlet.best.map(|b| (b.wins, b.top))), (None, Some((1, 5))));
        m.step(Dev::Keys, press(|p| p.ok = true)); // Try again
        let r = m.gauntlet.run.as_ref().unwrap();
        assert_eq!((r.start, r.you.0, r.games, r.wins()), (5, 3, 6, 0));
    }

    /// F26: a rung won, Play opens the character select on the last pick; another character readied plays the next
    /// match and is kept in the saved run; the computer player is drawn again when it was on that character.
    #[test]
    fn gauntlet_pick_changes_between_rungs() {
        set_ranks(&ranks());
        let l = ladder(&ranks());
        let ok = press(|p| p.ok = true);
        let mut m = Menu::default();
        let mut out = Vec::new();
        m.gauntlet.run = Some(Run::new(&l, 3, Some(0), 4, 7));
        m.gauntlet_open(&mut out);
        m.screen = Screen::Gauntlet;
        m.gauntlet_record(0, [4, 1], &mut out);
        let r = m.gauntlet.run.clone().unwrap();
        assert_eq!((r.wins(), r.you.0), (1, 0));
        m.sel = 0;
        m.step(Dev::Keys, ok); // Play
        assert_eq!((m.screen, m.players[0].char(), m.players[0].ready), (Screen::Chars, 0, false));
        // onto the computer player's own character: it is drawn again on another
        let to = r.foe.0;
        m.players[0].cursor = GRID.iter().position(|g| g.0 == to).unwrap();
        m.players[0].costume = 2;
        let out = m.step(Dev::Keys, ok);
        assert!(out.contains(&Effect::GauntletSave) && out.contains(&Effect::Launch), "{out:?}");
        let r = m.gauntlet.run.clone().unwrap();
        assert_eq!((r.you, r.wins()), ((to, 2), 1));
        assert_ne!(r.foe.0, to);
        assert!(l[rung_of(&l, r.rank)].picks.contains(&r.foe));
        assert_eq!((m.screen, [m.players[0].char(), m.players[1].char()]), (Screen::Playing, [to, r.foe.0]));
        assert_eq!(m.players[0].costume, 2);
        // the saved run keeps the latest pick
        let back: Saved = serde_json::from_str(&serde_json::to_string(&Saved { run: m.gauntlet.run.clone(), best: None, team: None }).unwrap()).unwrap();
        assert_eq!(back.run.unwrap().you, (to, 2));
        // ○ on the pick goes back to the Ladder with the run as it was
        m.screen = Screen::Gauntlet;
        m.gauntlet.playing = false;
        m.sel = 0;
        m.step(Dev::Keys, ok);
        m.step(Dev::Keys, press(|p| p.back = true));
        assert_eq!((m.screen, m.gauntlet.page, m.gauntlet.run.as_ref().map(|r| r.you)), (Screen::Gauntlet, Page::Ladder, Some((to, 2))));
    }

    #[test]
    fn give_up_ends_the_run() {
        set_ranks(&ranks());
        let mut m = Menu::default();
        let mut out = Vec::new();
        m.gauntlet_open(&mut out);
        m.gauntlet_begin(&mut out);
        m.step(Dev::Keys, press(|p| p.right = true)); // Give up
        m.step(Dev::Keys, press(|p| p.ok = true));
        let o = m.gauntlet.over.as_ref().expect("over");
        assert_eq!((m.gauntlet.page, o.lost, m.gauntlet.run.is_none()), (Page::Over, None, true));
    }
}
