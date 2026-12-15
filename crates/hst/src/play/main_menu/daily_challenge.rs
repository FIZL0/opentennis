//! F41: the Daily challenge, on the Online menu beside Team up. One challenge a day, the same for every player: the
//! US Eastern date seeds it (F97: the day rolls over at 12:00 AM New York time, EST or EDT), so any two machines build
//! the same day's tiers. A run is [`TIERS`] singles matches against the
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

mod celebrate;
mod draw;
mod duo;
mod page;
mod results;
pub(in crate::play::main_menu) mod scroll;
mod sample;
mod team;
mod kinds;
mod name;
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
#[cfg(test)]
mod tests_run;
#[cfg(test)]
mod tests_celebrate;
#[cfg(test)]
mod tests_name;
#[cfg(test)]
mod tests_bleed;
#[cfg(test)]
mod tests_scroll;

use std::sync::{Arc, Mutex};

use bevy::log::warn;
use serde::{Deserialize, Serialize};

use super::gauntlet::Char;
use super::gauntlet::{TeamStyle, TeamStyles, team_allowed, team_styles};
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
    team_pairs_styled(day, modded, &team_styles())
}

/// F95: [`team_pairs_for`] by the play styles `styles` (the disc's, so the same on every machine): each tier's second
/// player the first of the day's shuffled characters not yet drawn whose style pairs with the tier's player (none
/// left: one drawn already, else any other character that pairs).
pub(super) fn team_pairs_styled(day: &str, modded: bool, styles: &TeamStyles) -> Vec<(usize, usize)> {
    let ts = tiers_for(day, modded);
    let seed = if modded { format!("hst-daily/modded/team/1/{day}") } else { format!("hst-daily/team/1/{day}") };
    let mut d = Dice::new(seed_of(&seed));
    let mut chars: Vec<usize> = (0..CHARS).filter(|c| ts.iter().all(|t| t.foe.0 != *c)).collect();
    d.shuffle(&mut chars);
    let mut drawn: Vec<usize> = Vec::new();
    (0..TIERS)
        .map(|t| {
            let foe = ts[t].foe.0;
            let fits = |c: &usize| *c != foe && team_allowed(styles.disc(foe), styles.disc(*c));
            let c = chars.iter().find(|c| fits(c) && !drawn.contains(c))
                .or_else(|| chars.iter().find(|c| fits(c)))
                .copied()
                .or_else(|| (0..CHARS).find(fits))
                .unwrap_or(chars[t % chars.len()]);
            drawn.push(c);
            (c, d.below(COSTUMES))
        })
        .collect()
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
        // F93: every tier plays with shot markers off
        markers_off: true,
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
    /// F92: your hand, and the partner's costume and hand: with the characters above, the run's locked pick (every
    /// tier after the first plays on it).
    #[serde(default)]
    pub swap: bool,
    #[serde(default)]
    pub partner_costume: usize,
    #[serde(default)]
    pub partner_swap: bool,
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
    /// F84: the celebration is up over the page (every tier of the shown run won), its Leaderboard or Menu chosen.
    pub celebrate: bool,
    /// F85: the name keys are up over the page (`name.rs`).
    pub naming: Option<name::Naming>,
    /// F85: the name keys a finished run opened were closed without a name: the run stays off its board this visit
    /// until Refresh asks again.
    pub name_later: bool,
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
            Kind::Singles => self.player_id(),
            Kind::Doubles => pair_id(&self.player_id()),
            Kind::Team => team_id(&self.player_id()),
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

impl Daily {
    /// F113: this player's id on the boards: their account's ID when they have one (`net::account`), else the random
    /// one the Daily keeps (the tests': always the Daily's).
    pub(super) fn player_id(&self) -> String {
        if cfg!(test) {
            return self.saved.id.clone();
        }
        crate::net::account::id().unwrap_or_else(|| self.saved.id.clone())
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



fn char_name(c: usize) -> &'static str {
    CHAR_NAMES.get(c).copied().unwrap_or("?")
}

pub(super) use name::{layout, name_keys};
pub(super) use sample::sample;

