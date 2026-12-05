//! F41: the Daily challenge, on the Online menu beside Team up. One challenge a day, the same for every player: the
//! UTC date seeds it, so any two machines build the same day's tiers. A run is [`TIERS`] singles matches against the
//! computer, one tier after another, each on a stock character and costume with its own stats and skill level (CPU
//! overrides, `cpu_override`), and every tier is already a hard one. A loss, or a match left before its end, ends the
//! run; one run a day. A finished run goes on the day's online leaderboard (`net::daily`): how far each player got,
//! their games won and lost and their average Match Rating.
//!
//! F43: a Team up lobby plays the day's tiers too, as doubles (Team up's Daily challenge): each tier's computer player
//! with a second one drawn for the day, both on the tier's override. The host's page over the lobby lines each tier up
//! (`online::team`, whose run carries the match and its overrides to every machine); the host keeps the team's run
//! (one a day, beside their own) and puts it on the day's board as one entry, both players' names on it.
//!
//! F58: the page is drawn as Challenge's and Gauntlet's are (`draw`): the day's tiers as match cards, the highlighted
//! one's Match conditions panel beside them with its computer players in 3D and their stats. Play picks your player
//! on the normal roster before each tier (`pick`: any character, a mod character too, any costume). Beside the
//! Singles daily there's a Doubles daily (□ swaps): the team run's tiers played offline, you and a computer partner
//! or a second human here, its own run a day and its own board.
//!
//! F59: the day's computer players on the Singles and Doubles daily come from the mod store's characters too, drawn
//! by the date (`store_foes`); one not on this machine is downloaded before its tier.
//!
//! F70: two kinds of daily, Stock and Modded (△ swaps, Stock first). The Stock daily's computer players and your
//! pick come from the stock roster only; the Modded daily is F59's (store characters among the day's players, any
//! character picked). Each kind has its own runs and its own Singles and Doubles boards, so a Modded run never counts
//! on a Stock board. A Team up lobby's team run is stock (its lineup and its board).

mod draw;
mod kinds;
mod pick;
mod store_foes;
#[cfg(test)]
mod tests_pick;
#[cfg(test)]
mod tests_store;
#[cfg(test)]
mod tests_cursor;
#[cfg(test)]
mod tests_kinds;
#[cfg(test)]
mod tests_next;
#[cfg(test)]
mod tests_board;

use std::sync::{Arc, Mutex};

use bevy::log::warn;
use serde::{Deserialize, Serialize};

use super::gauntlet::Char;
use super::{CHAR_NAMES, CHARS, COSTUMES, COURTS, Effect, Menu, Press, Screen, UMPIRES, Who};
use crate::net::daily::{self as board, Entry};
use crate::play::challenge::{self, Cpu, Setup};
use crate::play::cpu_override::Override;
use crate::play::save_game;
use crate::play::tournament::Dice;

/// Tiers in a day's run.
pub(super) const TIERS: usize = 5;
/// Each tier's skill level (AI rank): Master, Guru, Legend, King, Superstar.
const RANKS: [u8; TIERS] = [10, 12, 13, 15, 16];
/// Each tier's best grade (5 A, 6 S); a grade is it or one below, drawn for the day (the last tier all S).
const TOP_GRADE: [u8; TIERS] = [5, 5, 6, 6, 6];
/// Games in each tier's one set.
const GAMES: [u8; TIERS] = [3, 3, 4, 4, 4];
/// The grades' letters, F (0) to S (6), as the character select shows them.
const LETTERS: &[u8; 7] = b"FEDCBAS";
/// F58: the page's rows: the tiers' cards, then Play and Leaderboard.
pub(super) const PLAY_ROW: usize = TIERS;
pub(super) const BOARD_ROW: usize = TIERS + 1;
const ROWS: usize = TIERS + 2;

/// One tier of a day: the computer player (character, costume), where and how long it's played, and its override.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Tier {
    pub foe: (usize, usize),
    pub court: u8,
    pub umpire: u8,
    pub games: u8,
    pub over: Override,
}

/// Day `day`'s (YYYYMMDD) tiers: the same on every machine.
#[cfg(test)]
pub(super) fn tiers(day: &str) -> Vec<Tier> {
    tiers_for(day, false)
}

/// F79: day `day`'s tiers of the Stock daily, or (`modded`) the Modded daily's own: a draw seeded apart, so its
/// courts, umpires, grades and stand-in players differ from the Stock daily's that day.
pub(super) fn tiers_for(day: &str, modded: bool) -> Vec<Tier> {
    let seed = if modded { format!("hst-daily/modded/1/{day}") } else { format!("hst-daily/1/{day}") };
    let mut d = Dice::new(seed_of(&seed));
    let mut chars: Vec<usize> = (0..CHARS).collect();
    d.shuffle(&mut chars);
    (0..TIERS)
        .map(|t| {
            let foe = (chars[t], d.below(COSTUMES));
            let stats = std::array::from_fn(|_| if t + 1 == TIERS { 6 } else { TOP_GRADE[t] - d.below(2) as u8 });
            Tier { foe, court: d.below(COURTS) as u8, umpire: d.below(UMPIRES) as u8, games: GAMES[t], over: Override { stats: Some(stats), rank: Some(RANKS[t]) } }
        })
        .collect()
}

fn seed_of(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

/// F43: day `day`'s second computer player for each tier of its team run (character, costume): the same on every
/// machine, a different character each tier and none of the day's own tiers' players.
#[cfg(test)]
pub(super) fn team_pairs(day: &str) -> Vec<(usize, usize)> {
    team_pairs_for(day, false)
}

/// F79: [`team_pairs`] of the Stock daily, or (`modded`) of the Modded daily's own draw ([`tiers_for`]).
pub(super) fn team_pairs_for(day: &str, modded: bool) -> Vec<(usize, usize)> {
    let ts = tiers_for(day, modded);
    let seed = if modded { format!("hst-daily/modded/team/1/{day}") } else { format!("hst-daily/team/1/{day}") };
    let mut d = Dice::new(seed_of(&seed));
    let mut chars: Vec<usize> = (0..CHARS).filter(|c| ts.iter().all(|t| t.foe.0 != *c)).collect();
    d.shuffle(&mut chars);
    (0..TIERS).map(|t| (chars[t % chars.len()], d.below(COSTUMES))).collect()
}

/// F43: tier `t` of day `day` as a Team up lobby's doubles match: the tier's computer player and the day's second one,
/// both on the tier's override.
#[cfg(test)]
pub(super) fn team_setup_of(day: &str, t: usize) -> Option<Setup> {
    team_setup_for(day, t, false)
}

/// F79: [`team_setup_of`] of the Stock daily, or (`modded`) of the Modded daily's own draw.
pub(super) fn team_setup_for(day: &str, t: usize, modded: bool) -> Option<Setup> {
    let tier = tiers_for(day, modded).into_iter().nth(t)?;
    let (ch, co) = team_pairs_for(day, modded)[t];
    let mut s = setup_of(&tier);
    s.entry.id = t;
    s.doubles = true;
    s.cpus.push(Cpu { character: ch as u8, costume: Some(co as u8), setup: u32::from_le_bytes([hst_sim::ai::menu_row(ch as u8, co as u8), 0, 0, 0]), over: tier.over });
    Some(s)
}

/// Tier `t`'s match as Challenge's launch takes it: one set, singles, the computer player on its override.
fn setup_of(t: &Tier) -> Setup {
    let (ch, co) = (t.foe.0 as u8, t.foe.1 as u8);
    let row = hst_sim::ai::menu_row(ch, co);
    Setup {
        entry: challenge::Entry { id: 0, rank: 0, wins_needed: 0, reward: None, was_cleared: false, cleared_count: 0 },
        doubles: false,
        court: t.court,
        umpire: t.umpire,
        sets: 1,
        games: t.games,
        grade: None,
        handicap: None,
        fixed_camera: false,
        markers_off: false,
        cpus: vec![Cpu { character: ch, costume: Some(co), setup: u32::from_le_bytes([row, 0, 0, 0]), over: t.over }],
    }
}

/// A tier's stats as the select's five letters.
fn letters(o: &Override) -> String {
    o.stats.map_or(String::new(), |g| g.iter().map(|&g| LETTERS[g.min(6) as usize] as char).collect())
}

/// The day's run.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Run {
    /// Your character (a disc character's number; F58: 0 with `you_mod`).
    pub you: usize,
    /// F58: your mod character's id, when you played one; your costume (as the roster numbers it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub you_mod: Option<String>,
    #[serde(default)]
    pub costume: usize,
    /// Tiers cleared, games won and lost, each match's Match Rating (yours).
    pub cleared: u8,
    pub games: [u16; 2],
    #[serde(default)]
    pub ratings: Vec<u16>,
    /// A match is under way (a run found so after a quit or crash lost it), the run is over, it's on the board.
    #[serde(default)]
    pub playing: bool,
    #[serde(default)]
    pub over: bool,
    #[serde(default)]
    pub posted: bool,
    /// F43: a team's run (Team up's Daily challenge; F58: a Doubles daily's too): both players' names, as its board
    /// entry shows them, and the teammate's character (`you` the host's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partner: Option<usize>,
    /// F58: the partner's mod character's id, when it is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partner_mod: Option<String>,
    /// F58: the players' characters' names for the board, when a mod character played (`Entry::names`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<String>,
}

impl Run {
    /// F58: your character as a Gauntlet run keeps one (a disc character or a mod character by its id).
    pub(super) fn you_char(&self) -> Char {
        self.you_mod.clone().map_or(Char::Disc(self.you), Char::Mod)
    }

    /// F58: the partner's character, in a doubles run.
    pub(super) fn partner_char(&self) -> Option<Char> {
        self.partner_mod.clone().map(Char::Mod).or(self.partner.map(Char::Disc))
    }
}

/// What's kept between sessions (`save_game::daily`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Saved {
    /// This player's id on the leaderboard (random, made once).
    pub id: String,
    /// The run's day (YYYYMMDD) and the run (none: not started).
    pub day: String,
    pub run: Option<Run>,
    /// F43: the day's team run, hosted from this machine (none: not started).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<Run>,
    /// F58: the day's Doubles daily run on this machine (you and a computer partner or a second human).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doubles: Option<Run>,
    /// F59: the day's computer players as drawn (kept once a run of the day has started); F70: the Modded daily's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lineup: Option<store_foes::Lineup>,
    /// F70: the Modded daily's runs (`run` and `doubles` above are the Stock daily's).
    #[serde(default)]
    pub modded: Runs,
    /// F70: saved since the two kinds split (a save from before keeps its runs, which drew from the store, as the
    /// Modded daily's).
    #[serde(default)]
    pub kinds: bool,
}

/// F70: one kind of daily's runs of the day: Singles and Doubles.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Runs {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<Run>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doubles: Option<Run>,
}

/// The saved run (the tests' own: none, never the player's file).
fn load() -> Saved {
    if cfg!(test) {
        return Saved::default();
    }
    save_game::daily::read().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn save(s: &Saved) {
    if cfg!(test) {
        return;
    }
    if let Err(e) = save_game::daily::write(&serde_json::to_string(s).unwrap_or_default()) {
        warn!("daily.json: {e}");
    }
}

/// One of the day's boards as last read (shared with its read in the background): F58 the Singles board, or the
/// Doubles board (F70: of the Stock daily or the Modded daily).
#[derive(Debug, Default)]
pub(super) struct Board {
    pub day: String,
    pub list: Option<Vec<Entry>>,
    pub why: Option<String>,
    pub busy: bool,
    /// The day whose run went on the board (its save to be marked), and (the Singles board) whose team run did.
    pub posted: Option<String>,
    pub posted_team: Option<String>,
}

/// F58: which of the day's runs: the Singles daily, the Doubles daily, or a Team up lobby's team run (F43).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Singles,
    Doubles,
    Team,
}

/// The Daily challenge's state on this machine (`View::daily`).
#[derive(Clone, Debug, Default)]
pub struct Daily {
    /// Its page is up.
    pub open: bool,
    pub saved: Saved,
    /// A Daily challenge match was launched from here: its result comes back to the run.
    pub playing: bool,
    pub setup: Option<Setup>,
    /// F58: your last pick on the roster (character, costume as the roster numbers it) and hand; `None`: the Random
    /// card.
    pub you: Option<(Who, usize)>,
    pub swap: bool,
    /// The Singles board, and (F58) the Doubles board (the Doubles daily's runs); F70: the Modded daily's.
    pub board: Arc<Mutex<Board>>,
    pub board_pair: Arc<Mutex<Board>>,
    /// F70: the Stock daily's Singles board (a Team up run goes on it) and Doubles board.
    pub board_stock: Arc<Mutex<Board>>,
    pub board_stock_pair: Arc<Mutex<Board>>,
    /// F70: the page shows the Modded daily (△ swaps; it opens on the Stock daily).
    pub modded: bool,
    /// F43: the team run's page is up over a Team up lobby (the host's): its matches' results go to the team run.
    pub team: bool,
    /// F58: the page shows the Doubles daily (□ swaps; F54: Friends here opens on it).
    pub duo: bool,
    /// F58: your partner's last pick and hand (`None`: the Random card), and the second human's device in the
    /// partner's seat (`None`: a computer partner).
    pub mate: Option<(Who, usize)>,
    pub mate_swap: bool,
    pub mate_dev: Option<super::Dev>,
    /// F59: the day's lineup was drawn since the page opened; the store downloads the next tier waits on.
    pub drawn: bool,
    pub fetch: Option<store_foes::Fetch>,
}

impl Daily {
    /// Today's runs (new ones when the saved runs are another day's): the saved ones brought up to date.
    /// Returns an earlier day's runs not yet on their board (ended, or under way when the game closed: lost), with
    /// their day and kind and (F70) whether they're the Modded daily's, for the caller to post there.
    fn today(&mut self, today: &str) -> Vec<(String, Kind, bool, Run)> {
        let s = &mut self.saved;
        if s.id.is_empty() {
            s.id = format!("{:016x}", super::dice());
        }
        if !s.kinds {
            // F70: a save from before the two kinds: its runs drew from the store
            s.modded = Runs { run: s.run.take(), doubles: s.doubles.take() };
            s.kinds = true;
        }
        let posted = |b: &Arc<Mutex<Board>>| b.lock().unwrap().posted.clone();
        let (posted, posted_pair, stock, stock_pair) = (posted(&self.board), posted(&self.board_pair), posted(&self.board_stock), posted(&self.board_stock_pair));
        let posted_team = self.board_stock.lock().unwrap().posted_team.clone();
        let mut left = Vec::new();
        if s.day != today {
            let old = std::mem::replace(&mut s.day, today.to_string());
            let runs = [
                (Kind::Singles, false, s.run.take(), &stock),
                (Kind::Doubles, false, s.doubles.take(), &stock_pair),
                (Kind::Team, false, s.team.take(), &posted_team),
                (Kind::Singles, true, s.modded.run.take(), &posted),
                (Kind::Doubles, true, s.modded.doubles.take(), &posted_pair),
            ];
            for (kind, modded, run, on) in runs {
                if let Some(r) = run.filter(|r| (r.over || r.playing) && !r.posted && on.as_deref() != Some(old.as_str())) {
                    left.push((old.clone(), kind, modded, Run { playing: false, over: true, ..r }));
                }
            }
        }
        let runs = [
            (s.run.as_mut(), &stock),
            (s.doubles.as_mut(), &stock_pair),
            (s.team.as_mut(), &posted_team),
            (s.modded.run.as_mut(), &posted),
            (s.modded.doubles.as_mut(), &posted_pair),
        ];
        for (run, on) in runs {
            let Some(r) = run else { continue };
            if r.playing {
                // a match under way when the game last closed: lost
                (r.playing, r.over) = (false, true);
            }
            if on.as_deref() == Some(today) {
                r.posted = true;
            }
        }
        left
    }

    /// The run's entry on the board.
    #[cfg(test)]
    fn entry(&self, name: &str) -> Option<Entry> {
        self.run_of(Kind::Singles).map(|r| self.entry_of(r, Kind::Singles, name))
    }

    /// A run's entry: a team run (F43) or a Doubles daily's (F58) under the team's names and an id of its own, so
    /// each stands beside the player's own.
    fn entry_of(&self, r: &Run, kind: Kind, name: &str) -> Entry {
        let rating = (!r.ratings.is_empty()).then(|| (r.ratings.iter().map(|&x| x as u32).sum::<u32>() / r.ratings.len() as u32) as u16);
        let id = match kind {
            Kind::Singles => self.saved.id.clone(),
            Kind::Doubles => pair_id(&self.saved.id),
            Kind::Team => team_id(&self.saved.id),
        };
        let name = match (&r.team, kind) {
            (Some(t), Kind::Doubles | Kind::Team) => t.clone(),
            _ => name.chars().take(16).collect(),
        };
        // a doubles run always has a partner on the board (F59: a mod character by its id)
        let id_of = |c: Char| match c {
            Char::Disc(ch) => board::CharId::Disc(ch as u8),
            Char::Mod(id) => board::CharId::Mod(id),
        };
        let partner = match kind {
            Kind::Singles => None,
            _ => Some(r.partner_char().map_or(board::CharId::Disc(0), id_of)),
        };
        let mut e = Entry { name, id, character: 0, partner: None, names: r.names.clone(), mod_id: None, partner_mod: None, tiers: r.cleared, games: r.games, rating };
        e.set_chars(id_of(r.you_char()), partner);
        e
    }

    /// F58: the run the page shows.
    pub(super) fn kind(&self) -> Kind {
        match (self.team, self.duo) {
            (true, _) => Kind::Team,
            (false, true) => Kind::Doubles,
            (false, false) => Kind::Singles,
        }
    }

    /// A kind of run of the shown daily (F70: the Stock daily's, or the Modded daily's).
    pub(super) fn run_of(&self, kind: Kind) -> Option<&Run> {
        let s = &self.saved;
        match kind {
            Kind::Singles if self.modded => s.modded.run.as_ref(),
            Kind::Doubles if self.modded => s.modded.doubles.as_ref(),
            Kind::Singles => s.run.as_ref(),
            Kind::Doubles => s.doubles.as_ref(),
            Kind::Team => s.team.as_ref(),
        }
    }

    fn run_mut(&mut self, kind: Kind) -> &mut Option<Run> {
        let s = &mut self.saved;
        match kind {
            Kind::Singles if self.modded => &mut s.modded.run,
            Kind::Doubles if self.modded => &mut s.modded.doubles,
            Kind::Singles => &mut s.run,
            Kind::Doubles => &mut s.doubles,
            Kind::Team => &mut s.team,
        }
    }

    /// F70: whether a kind of run of the shown daily is a Stock one (a Team up run always is).
    pub(super) fn stock(&self, kind: Kind) -> bool {
        kind == Kind::Team || !self.modded
    }

    /// F70: a Modded daily's run of the day has started (its lineup is kept from then on).
    pub(super) fn modded_started(&self) -> bool {
        self.saved.modded.run.is_some() || self.saved.modded.doubles.is_some()
    }

    /// The run the page shows: the team run on a Team up lobby's page, the Doubles daily's, else your own.
    pub(super) fn shown(&self) -> Option<&Run> {
        self.run_of(self.kind())
    }

    /// F58: the board a kind of run goes on (a Team up run on the Singles one, as before); F70: the shown daily's
    /// (a Team up run on the Stock daily's).
    pub(super) fn board_of(&self, kind: Kind) -> &Arc<Mutex<Board>> {
        match (self.stock(kind), kind == Kind::Doubles) {
            (true, true) => &self.board_stock_pair,
            (true, false) => &self.board_stock,
            (false, true) => &self.board_pair,
            (false, false) => &self.board,
        }
    }

    /// F58: the tier the shown run plays next (`None`: the run is over).
    pub(super) fn next_tier(&self) -> Option<usize> {
        match self.shown() {
            None => Some(0),
            Some(r) if r.over || r.cleared as usize >= TIERS => None,
            Some(r) => Some(r.cleared as usize),
        }
    }

    /// F58: the page's row a fresh look starts on: the next tier's card (the run over: Leaderboard).
    pub(super) fn first_row(&self) -> usize {
        self.next_tier().unwrap_or(BOARD_ROW)
    }

    /// F58: the shown run's next match (`None`: the run is over): tier `t` of the day, singles or (the Doubles daily,
    /// a team run) against the tier's computer pair.
    pub(super) fn next_setup(&self) -> Option<Setup> {
        let t = self.next_tier()?;
        // F79: the Modded daily's tiers from its own draw
        let modded = !self.stock(self.kind());
        match self.kind() {
            Kind::Singles => tiers_for(&self.saved.day, modded).get(t).map(setup_of),
            Kind::Doubles | Kind::Team => team_setup_for(&self.saved.day, t, modded),
        }
    }
}

/// F43: the board id of the team runs hosted by player `id`.
fn team_id(id: &str) -> String {
    format!("{id}t")
}

/// F58: the board id of player `id`'s Doubles daily runs.
fn pair_id(id: &str) -> String {
    format!("{id}{}", board::PAIR)
}

/// A team's name on the board: both players' names, cut short to fit.
fn team_name(a: &str, b: &str) -> String {
    let short = |n: &str| n.chars().take(7).collect::<String>();
    format!("{} & {}", short(a), short(b))
}

/// F70: the name day `day`'s boards go by online: the Modded daily's the day's own (as every board was before), the
/// Stock daily's the day marked as its.
fn board_day(day: &str, stock: bool) -> String {
    if stock { format!("{day}s") } else { day.to_string() }
}

/// Reads one of day `day`'s boards (F58: `doubles` the Doubles board; F70: `stock` the Stock daily's), or (`post`)
/// puts the entry on it first, in the background.
fn fetch(b: &Arc<Mutex<Board>>, day: &str, doubles: bool, stock: bool, post: Option<Entry>) {
    // the tests never reach the network
    if cfg!(test) {
        return;
    }
    {
        let mut s = b.lock().unwrap();
        if s.busy {
            return;
        }
        (s.busy, s.why) = (true, None);
        if s.day != day {
            (s.day, s.list) = (day.to_string(), None);
        }
    }
    let (b, day, online) = (b.clone(), day.to_string(), board_day(day, stock));
    board::spawn(async move {
        let (posting, team) = (post.is_some(), post.as_ref().is_some_and(|e| e.id.ends_with('t')));
        let r = match post {
            Some(e) => board::post(&online, e).await,
            None => board::board(&online, doubles).await,
        };
        let mut s = b.lock().unwrap();
        s.busy = false;
        match r {
            Ok(list) => {
                s.list = Some(list);
                if team {
                    s.posted_team = Some(day);
                } else if posting {
                    s.posted = Some(day);
                }
            }
            Err(e) => s.why = Some(e),
        }
    });
}

impl Menu {
    fn daily_name(&self) -> String {
        self.net.cfg.as_ref().map_or_else(|| "Player".into(), |c| c.name.clone())
    }

    /// Today's runs brought up; an earlier day's run left off its board (offline, or the game closed) put on that
    /// day's board.
    fn daily_today(&mut self) {
        let name = self.daily_name();
        let d = &mut self.net.daily;
        for (day, kind, modded, run) in d.today(&board::today()) {
            if cfg!(test) {
                continue;
            }
            let e = d.entry_of(&run, kind, &name);
            let day = board_day(&day, kind == Kind::Team || !modded);
            board::spawn(async move {
                if let Err(e) = board::post(&day, e).await {
                    warn!("daily board {day}: {e}");
                }
            });
        }
    }

    /// The Clubhouse's Daily tile: its page, today's runs and board (the Singles daily's; F54 Friends here: the
    /// Doubles daily's, `daily_duo_open`).
    pub(super) fn daily_open(&mut self, out: &mut Vec<Effect>) {
        self.net.daily.saved = load();
        self.daily_today();
        let d = &mut self.net.daily;
        save(&d.saved);
        d.duo = false;
        d.modded = false;
        d.open = true;
        d.drawn = false;
        self.sel = d.first_row();
        out.push(Effect::Sound(2));
        self.daily_refresh();
    }

    /// The shown board read again; a finished run not on it yet is put there first.
    fn daily_refresh(&mut self) {
        let name = self.daily_name();
        let d = &self.net.daily;
        let kind = d.kind();
        let post = d.shown().filter(|r| r.over && !r.posted).map(|r| d.entry_of(r, kind, &name));
        fetch(d.board_of(kind), &d.saved.day, kind == Kind::Doubles, d.stock(kind), post);
    }

    /// A press on the Daily challenge page: ↑↓ a row (a tier's card, Play, Leaderboard), ✕ on the next tier's card or
    /// Play picks your player for it on the roster (the run over: reads the board again), ✕ on Leaderboard reads it
    /// again, □ Singles / Doubles, △ Stock / Modded (F70), ○ home.
    pub(super) fn daily_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        if (k.page || k.card) && self.net.daily.fetch.is_some() {
            return out.push(Effect::Sound(1));
        }
        if k.card {
            return self.daily_swap_kind(out);
        }
        if k.page {
            let d = &mut self.net.daily;
            d.duo = !d.duo;
            self.sel = d.first_row();
            // M201: back on the Singles daily is Just me
            let (duo, mate) = (d.duo, d.mate_dev);
            self.daily_friends_follow(duo, mate);
            out.push(Effect::Sound(0));
            return self.daily_refresh();
        }
        super::step_rows(k, ROWS, &mut self.sel, out);
        if k.back {
            self.net.daily.open = false;
            // F53: opened from the Clubhouse's Daily tile: back there (F55: no Online menu: else home too)
            out.push(Effect::Sound(1));
            return self.online_home(out);
        }
        if !k.ok {
            return;
        }
        let next = self.net.daily.next_tier();
        match self.sel {
            BOARD_ROW => {
                self.daily_refresh();
                out.push(Effect::Sound(0));
            }
            PLAY_ROW if next.is_none() => {
                self.daily_refresh();
                out.push(Effect::Sound(0));
            }
            // F59: the tier's players still downloading
            _ if self.net.daily.fetch.is_some() => out.push(Effect::Sound(1)),
            PLAY_ROW => self.daily_pick(out),
            t if Some(t) == next => self.daily_pick(out),
            _ => out.push(Effect::Sound(1)),
        }
    }

    /// At the launch: a Daily challenge match's rules in the flags (its computer player's override), no earlier result
    /// waiting.
    pub(super) fn daily_flags(&self, a: Vec<String>) -> Vec<String> {
        // B894: an offline Daily tier ends on Next Match (a win, tiers left) and Return to the Menu
        crate::play::match_stats::next::set_daily(self.daily_end_menu());
        match (&self.net.daily.setup, self.net.daily.playing) {
            (Some(s), true) => {
                save_game::clear_result();
                super::challenge_match::challenge_rules(a, s)
            }
            _ => a,
        }
    }

    /// Every frame (`after_result`): back from a Daily challenge match, its result into the run (a win a tier
    /// cleared, a loss or a match left unfinished the run over and onto the board), the page up again. `true`: it was
    /// one.
    pub(super) fn daily_frame(&mut self, out: &mut Vec<Effect>) -> bool {
        self.daily_store_frame(out);
        if !self.net.daily.playing || self.screen == Screen::Playing {
            return false;
        }
        crate::play::match_stats::next::set_daily(None);
        let pick = crate::play::match_stats::next::take();
        let r = save_game::take_result().map(|r| (r.winner == 0, [r.games[0][0].max(0) as u16, r.games[1][0].max(0) as u16], r.rating.map(|x| x[0].max(0) as u16)));
        let team = self.net.daily.team;
        self.daily_record(r);
        out.push(Effect::Sound(2));
        if !team {
            self.daily_after_menu(pick, out);
        }
        true
    }

    /// B894: the launched match's end-of-match menu: `Some(last)` for an offline Daily tier (`last`: the day's last
    /// tier, no Next Match after it), `None` for anything else (a Team up run's tier has the lobby's).
    pub(super) fn daily_end_menu(&self) -> Option<bool> {
        let d = &self.net.daily;
        (d.setup.is_some() && d.playing && !d.team).then(|| d.next_tier().is_none_or(|t| t + 1 >= TIERS))
    }

    /// B894: back from an offline Daily tier with its result in the run, the end-of-match menu's `pick` done: Next
    /// Match (the run going on) opens the next tier's player pick as Play on the page does, Return to the Menu goes
    /// home as ○ on the page does; anything else (none, Next Match with the run over) leaves the page up.
    fn daily_after_menu(&mut self, pick: Option<crate::play::match_stats::next::Next>, out: &mut Vec<Effect>) {
        use crate::play::match_stats::next::Next;
        match pick {
            Some(Next::NextMatch) if self.net.daily.next_tier().is_some() => self.daily_pick(out),
            Some(Next::Menu) => {
                self.net.daily.open = false;
                self.online_home(out);
            }
            _ => {}
        }
    }

    /// The match's result into the run: won, its games (yours first) and your Match Rating; `None`: left unfinished.
    /// F43: a team run's match back on the host's page over the lobby.
    fn daily_record(&mut self, r: Option<(bool, [u16; 2], Option<u16>)>) {
        let d = &mut self.net.daily;
        (d.playing, d.setup) = (false, None);
        let kind = d.kind();
        if d.team {
            self.screen = Screen::Lobby;
        } else {
            d.open = true;
            self.screen = Screen::Online;
        }
        let Some(run) = d.run_mut(kind).as_mut() else { return };
        run.playing = false;
        match r {
            Some((won, games, rating)) => {
                run.games = [run.games[0] + games[0], run.games[1] + games[1]];
                run.ratings.extend(rating);
                run.cleared += u8::from(won);
                run.over = !won || run.cleared as usize >= TIERS;
            }
            None => run.over = true,
        }
        let over = run.over;
        save(&d.saved);
        self.sel = d.first_row();
        if over {
            self.daily_refresh();
        }
    }

    /// F58: the button legend under the page.
    pub(super) fn daily_legend(&self) -> Vec<(super::legend::Act, &'static str)> {
        use super::legend::Act as L;
        let d = &self.net.daily;
        let ok = match self.sel {
            BOARD_ROW => Some("Refresh"),
            PLAY_ROW if d.next_tier().is_none() => Some("Refresh"),
            PLAY_ROW => Some("Play"),
            t if Some(t) == d.next_tier() => Some("Play"),
            _ => None,
        };
        let mut v = vec![(L::UpDown, "Move")];
        v.extend(ok.map(|w| (L::Ok, w)));
        if !d.team {
            v.push((L::Page, "Singles / Doubles"));
            v.push((L::Card, "Stock / Modded"));
        }
        v.push((L::Back, if d.team { "Lobby" } else { "Back" }));
        v
    }
}

/// F43: Team up's Daily challenge, the host's side (`online::team` lines the matches up and carries them).
impl Menu {
    /// The host's Start in a Team up lobby on the Daily challenge: the team run's page over the lobby.
    pub(super) fn daily_team_open(&mut self) {
        self.net.daily.saved = load();
        self.daily_today();
        let d = &mut self.net.daily;
        save(&d.saved);
        (d.team, d.duo) = (true, false);
        self.screen = Screen::Lobby;
        self.sel = d.first_row();
        self.daily_refresh();
    }

    /// A press on the team run's page: ↑↓ a row, ✕ on the next tier's card or Play lines it up for the team (the run
    /// over: reads the board again), ✕ on Leaderboard reads it again, ○ closes it for everyone.
    pub(super) fn daily_team_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        super::step_rows(k, ROWS, &mut self.sel, out);
        if k.back {
            return self.team_close(out);
        }
        if !k.ok {
            return;
        }
        let next = self.net.daily.next_tier();
        match self.sel {
            BOARD_ROW => {
                self.daily_refresh();
                out.push(Effect::Sound(0));
            }
            PLAY_ROW if next.is_none() => {
                self.daily_refresh();
                out.push(Effect::Sound(0));
            }
            PLAY_ROW => self.daily_team_play(out),
            t if Some(t) == next => self.daily_team_play(out),
            _ => out.push(Effect::Sound(1)),
        }
    }

    /// The team run's next tier as the lobby's match (its setup kept for the run's wire), lined up.
    fn daily_team_play(&mut self, out: &mut Vec<Effect>) {
        self.daily_today();
        let d = &mut self.net.daily;
        let Some(s) = d.next_setup() else { return out.push(Effect::Sound(1)) };
        d.setup = Some(s);
        save(&d.saved);
        self.team_match(out);
    }

    /// The team's two players as the tier went out (name, character; the host's first): the day's team run starts
    /// with them on its first tier.
    pub(super) fn daily_team_lined(&mut self, who: &[(String, usize)]) {
        let [(a, ca), (b, cb)] = who else { return };
        let d = &mut self.net.daily;
        if d.saved.team.is_none() {
            d.saved.team = Some(Run { you: *ca, team: Some(team_name(a, b)), partner: Some(*cb), ..Run::default() });
            save(&d.saved);
        }
    }

    /// At a team run's launch on the host: the match is under way (left unfinished, it ends the run) and its result
    /// comes back to the run.
    pub(super) fn daily_team_kept(&mut self) {
        let d = &mut self.net.daily;
        let Some(run) = d.saved.team.as_mut().filter(|_| d.team && d.setup.is_some()) else { return };
        run.playing = true;
        d.playing = true;
        save(&d.saved);
    }
}

/// F54: Friends here's Daily challenge: F58 the Doubles daily, player 2 your partner on their own pad.
impl Menu {
    /// The Clubhouse's Daily tile with Friends here: the page opens on the Doubles daily.
    pub(super) fn daily_duo_open(&mut self) {
        if !self.co_op() {
            return;
        }
        let d = &mut self.net.daily;
        d.duo = true;
        self.sel = d.first_row();
        self.daily_refresh();
    }

    /// A press from another device than player 1's on the Doubles daily's page (true: taken): ✕ takes the partner's
    /// seat (they pick on the roster at Play), their ○ leaves it to a computer partner.
    pub(super) fn daily_duo_press(&mut self, dev: super::Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        let d = &self.net.daily;
        if self.screen != Screen::Online || !d.open || !d.duo || d.team || d.playing || dev == super::Dev::Open {
            return false;
        }
        if d.mate_dev != Some(dev) {
            if k.ok && d.mate_dev.is_none() && (!self.co_op() || self.co_op_joins(dev)) {
                self.daily_mate_seat(Some(dev));
                out.push(Effect::Sound(2));
                return true;
            }
            return false;
        }
        if k.back {
            self.daily_mate_seat(None);
            out.push(Effect::Sound(1));
        }
        true
    }

    /// F58: the second human in the partner's seat (`None`: a computer partner), Friends here's player 2 too.
    pub(super) fn daily_mate_seat(&mut self, dev: Option<super::Dev>) {
        self.net.daily.mate_dev = dev;
        // M201: player 2 seated on the Doubles daily is Friends here
        if !self.net.daily.team {
            self.daily_friends_follow(self.net.daily.duo, dev);
        }
        if self.co_op() {
            self.co_op_set_mate(dev);
        }
    }
}

/// `HST_MENU=online-daily`: the page with today's run two tiers in and a sample board (nothing read or written);
/// F58 `online-daily-doubles` the Doubles daily's (a computer partner), `-board` after either the Leaderboard row
/// chosen; F70 with `HST_DAILY_MODDED=1` the Modded daily's (the Stock daily's without).
pub(super) fn sample(m: &mut Menu) {
    let menu = std::env::var("HST_MENU").unwrap_or_default();
    let doubles = menu.contains("-doubles");
    let d = &mut m.net.daily;
    let _ = d.today(&board::today());
    // F70: `HST_DAILY_MODDED` (or `HST_DAILY_STORE`) the Modded daily's page
    d.modded = ["HST_DAILY_MODDED", "HST_DAILY_STORE"].iter().any(|v| std::env::var_os(v).is_some());
    let run = Run { you: 6, cleared: 2, games: [6, 3], ratings: vec![84, 71], ..Run::default() };
    d.duo = doubles;
    let kind = d.kind();
    *d.run_mut(kind) = Some(if doubles { Run { team: Some(team_name("You", "Computer")), partner: Some(2), ..run } } else { run });
    (d.duo, d.you) = (doubles, Some((Who::Disc(6), 0)));
    let names = ["ACE-42", "Sunny Day", "MAYA", "netrusher", "Lobster", "K.O.", "deuce_bigalow", "Pip"];
    let mut list: Vec<Entry> = names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let partner = doubles.then_some(((i * 3 + 1) % CHARS) as u8);
            Entry { name: n.to_string(), id: format!("sample{i}"), character: (i * 5 % CHARS) as u8, partner, names: None, mod_id: None, partner_mod: None, tiers: (5 - i.min(9) / 2) as u8, games: [20 - i as u16, 4 + i as u16], rating: Some(95 - 3 * i as u16) }
        })
        .collect();
    list.push(d.shown().map(|r| d.entry_of(r, kind, "You")).unwrap());
    *d.board_of(kind).lock().unwrap() = Board { day: d.saved.day.clone(), list: Some(board::ranked(list)), ..Board::default() };
    d.open = true;
    m.sel = if menu.ends_with("-board") { BOARD_ROW } else { d.first_row() };
    if std::env::var_os("HST_DAILY_STORE").is_some() {
        store_sample(m);
    }
}

/// F59: `HST_DAILY_STORE=1` beside any `HST_MENU=online-daily…`: the day's draw with this machine's first mod character
/// as the next tier's computer player, and a store character not downloaded yet on the tier after it.
fn store_sample(m: &mut Menu) {
    let mut l = m.daily_lineup();
    let t = m.net.daily.next_tier().unwrap_or(0);
    if let Some(i) = (0..m.own_mods()).find(|&i| m.mods[i].costume_of.is_none() && !m.mods[i].joke()) {
        l.foes[t] = (Char::Mod(m.mods[i].id.clone()), 0);
    }
    let far = store_foes::StoreFoe { id: "f59_sample".into(), key: "sample/f59_sample".into(), name: "Store Player".into(), costumes: 1 };
    l.foes[(t + 1) % TIERS] = (Char::Mod(far.id.clone()), 0);
    l.store.push(far);
    let d = &mut m.net.daily;
    (d.saved.lineup, d.drawn) = (Some(l), true);
}

fn char_name(c: usize) -> &'static str {
    CHAR_NAMES.get(c).copied().unwrap_or("?")
}

pub(super) use draw::layout;

#[cfg(test)]
mod tests {
    use super::*;

    /// Two machines get the same day's challenge from the same date, another day's differs; every tier is hard (Master
    /// or better, no grade under B) and harder than the one before it.
    #[test]
    fn daily_challenge_same_day_same_tiers() {
        let a = tiers("20261201");
        assert_eq!(a, tiers("20261201"));
        assert_ne!(a, tiers("20261202"));
        assert_eq!(a.len(), TIERS);
        let mut chars: Vec<usize> = a.iter().map(|t| t.foe.0).collect();
        chars.dedup();
        assert_eq!(chars.len(), TIERS, "a different character each tier");
        for (i, t) in a.iter().enumerate() {
            let (rank, stats) = (t.over.rank.unwrap(), t.over.stats.unwrap());
            assert!(rank >= 10 && stats.iter().all(|&g| g >= 4), "tier {i}: {rank} {stats:?}");
            assert!(t.foe.0 < CHARS && t.foe.1 < COSTUMES && (t.court as usize) < COURTS && (t.umpire as usize) < UMPIRES);
            if i > 0 {
                assert!(rank > a[i - 1].over.rank.unwrap());
            }
        }
    }

    /// A tier's match reaches the match flags with its computer player's override in its slot (match slot 1), one
    /// set of the tier's games, singles.
    #[test]
    fn daily_challenge_flags_carry_the_override() {
        let t = &tiers("20261201")[2];
        let s = setup_of(t);
        let a = super::super::challenge_match::challenge_rules(vec!["--play".into()], &s);
        let f = crate::play::challenge_setup::Flags::from_args(&a);
        assert_eq!(f.cpus[1], t.over);
        assert_eq!(f.words[1].map(|w| w as u8), Some(hst_sim::ai::menu_row(t.foe.0 as u8, t.foe.1 as u8)));
        assert_eq!((s.doubles, s.sets, s.games), (false, 1, t.games));
    }

    /// The Clubhouse's Daily tile opens the page on tier 1's card; ✕ opens the roster (F58) with the tier's computer
    /// player locked, your pick there launches tier 1 with its override in the flags; back from the match unfinished,
    /// the run is over and the page up again; ○ goes back.
    #[test]
    fn daily_challenge_page_launch_and_back() {
        use super::super::Dev;
        let press = |f: fn(&mut Press)| {
            let mut k = Press::default();
            f(&mut k);
            k
        };
        let net = super::super::online::View { cfg: Some(crate::net::Online::default()), ..Default::default() };
        let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
        m.daily_open(&mut Vec::new());
        assert!(m.net.daily.open && m.sel == 0);
        m.step(Dev::Keys, press(|k| k.ok = true));
        let t = tiers(&m.net.daily.saved.day)[0].clone();
        assert_eq!((m.screen, m.doubles), (Screen::Chars, false));
        assert!(m.contest_locked(1) && m.players[1].ready && m.players[1].char() == t.foe.0);
        assert_eq!(m.contest_owner(1), Some(("Opponent", "Set by today's tier")));
        m.put(0, Some(Who::Disc(2)));
        let out = m.step(Dev::Keys, press(|k| k.ok = true));
        assert!(out.contains(&Effect::Launch), "{out:?}");
        assert_eq!((m.screen, m.net.daily.playing, m.doubles, m.players[0].char()), (Screen::Playing, true, false, 2));
        let a = m.daily_flags(m.args(&[]));
        assert_eq!(crate::play::challenge_setup::Flags::from_args(&a).cpus[1], t.over);
        assert!(a.contains(&"--singles".to_string()));
        m.screen = Screen::Main;
        let mut out = Vec::new();
        assert!(m.daily_frame(&mut out));
        let r = m.net.daily.saved.run.clone().unwrap();
        assert_eq!((r.you, r.cleared, r.over, m.screen, m.net.daily.open), (2, 0, true, Screen::Online, true));
        assert_eq!(m.sel, BOARD_ROW, "the run over: on the Leaderboard");
        assert!(!m.daily_frame(&mut out), "taken once");
        m.step(Dev::Keys, press(|k| k.back = true));
        // F55: no Online menu under it: home
        assert_eq!((m.screen, m.sel, m.net.daily.open), (Screen::Main, m.main_at(super::super::home::Row::Local), false));
    }

    /// F43: a day's team tiers are the same on every machine: each tier's own computer player and a second one, a
    /// different character, both on the tier's override, doubles.
    #[test]
    fn daily_challenge_team_tiers() {
        assert_eq!(team_pairs("20261201"), team_pairs("20261201"));
        let ts = tiers("20261201");
        for (i, t) in ts.iter().enumerate() {
            let s = team_setup_of("20261201", i).unwrap();
            assert!(s.doubles && s.cpus.len() == 2 && s.cpus.iter().all(|c| c.over == t.over));
            assert_eq!(s.cpus[0].character as usize, t.foe.0);
            assert!(ts.iter().all(|t| t.foe.0 != s.cpus[1].character as usize));
        }
        assert!(team_setup_of("20261201", TIERS).is_none());
    }

    /// F43: a team run's results go to the team run, not your own; the page stays over the lobby; its entry is the
    /// team's (both names, the teammate's character, an id of its own) and a finished one is posted once.
    #[test]
    fn daily_challenge_team_run() {
        let mut m = Menu::default();
        let _ = m.net.daily.today("20261201");
        m.net.daily.team = true;
        m.daily_team_lined(&[("Ann".into(), 3), ("Bo".into(), 5)]);
        m.net.daily.setup = team_setup_of("20261201", 0);
        m.daily_team_kept();
        assert!(m.net.daily.playing);
        m.daily_record(Some((true, [3, 1], Some(90))));
        assert_eq!((m.screen, m.net.daily.team, m.net.daily.open, m.net.daily.saved.run.clone()), (Screen::Lobby, true, false, None));
        m.daily_team_lined(&[("Cy".into(), 1), ("Di".into(), 2)]);
        m.net.daily.playing = true;
        m.daily_record(Some((false, [2, 3], Some(70))));
        let r = m.net.daily.saved.team.clone().unwrap();
        assert_eq!((r.cleared, r.games, r.over), (1, [5, 4], true));
        let e = m.net.daily.entry_of(&r, Kind::Team, "Ann");
        assert_eq!((e.name.as_str(), e.character, e.partner, e.tiers, e.rating), ("Ann & Bo", 3, Some(5), 1, Some(80)), "the team kept from its first tier");
        assert_eq!(e.id, team_id(&m.net.daily.saved.id));
        assert_ne!(e.id, m.net.daily.saved.id, "beside the player's own entry");
        m.net.daily.board_stock.lock().unwrap().posted_team = Some("20261201".into());
        let left = m.net.daily.today("20261202");
        assert!(left.is_empty(), "a posted team run isn't posted again");
        m.net.daily.saved.team = Some(Run { over: true, team: Some("A & B".into()), partner: Some(1), ..Run::default() });
        let left = m.net.daily.today("20261203");
        assert_eq!(left.len(), 1, "an earlier day's team run left off its board goes on it");
    }

    /// A run: wins clear tiers and add up the games; a loss ends it (onto the board); a match left unfinished, or one
    /// under way when the game closed, ends it too; a new day starts a new run.
    #[test]
    fn daily_challenge_run() {
        let mut m = Menu::default();
        let _ = m.net.daily.today("20261201");
        m.net.daily.saved.run = Some(Run { you: 3, playing: true, ..Run::default() });
        m.net.daily.playing = true;
        m.daily_record(Some((true, [3, 1], Some(90))));
        m.net.daily.playing = true;
        m.daily_record(Some((true, [3, 2], Some(70))));
        let r = m.net.daily.saved.run.clone().unwrap();
        assert_eq!((r.cleared, r.games, r.over, m.screen), (2, [6, 3], false, Screen::Online));
        let e = m.net.daily.entry("Sunny").unwrap();
        assert_eq!((e.tiers, e.games, e.rating, e.character), (2, [6, 3], Some(80), 3));
        m.daily_record(Some((false, [1, 4], None)));
        assert!(m.net.daily.saved.run.as_ref().unwrap().over);

        let mut d = Daily::default();
        let _ = d.today("20261201");
        d.saved.run = Some(Run { you: 1, playing: true, ..Run::default() });
        assert_eq!(d.today("20261201"), []);
        assert!(d.saved.run.as_ref().unwrap().over, "a match under way at a restart is lost");
        let id = d.saved.id.clone();
        let left = d.today("20261202");
        assert_eq!((d.saved.run.clone(), d.saved.id.clone()), (None, id), "a new day, the same player");
        assert_eq!(left.into_iter().map(|(day, k, modded, r)| (day, k, modded, r.over, r.you)).collect::<Vec<_>>(), [("20261201".into(), Kind::Singles, false, true, 1)], "yesterday's run left off its board goes on it");
        d.saved.run = Some(Run { you: 1, over: true, posted: true, ..Run::default() });
        assert_eq!(d.today("20261203"), [], "a posted run isn't posted again");
    }
}
