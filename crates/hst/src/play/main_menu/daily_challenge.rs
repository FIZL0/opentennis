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

use std::sync::{Arc, Mutex};

use bevy::log::warn;
use serde::{Deserialize, Serialize};

use super::home::{self, OFF, ON, fit_text, para};
use super::{CHAR_NAMES, CHARS, COSTUMES, COURTS, Draw, Effect, GOLD, INK, Menu, Press, Screen, Tex, UMPIRES, WHITE, pointer};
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
/// The page's rows: your character, Play, Back.
const ROWS: usize = 3;
const PLAY_ROW: usize = 1;
const BACK_ROW: usize = 2;
/// The Online menu's Daily challenge bar.
pub(super) const BAR_FILL: [f32; 3] = [120.0, 58.0, 34.0];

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
pub(super) fn tiers(day: &str) -> Vec<Tier> {
    let mut d = Dice::new(seed_of(&format!("hst-daily/1/{day}")));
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
pub(super) fn team_pairs(day: &str) -> Vec<(usize, usize)> {
    let ts = tiers(day);
    let mut d = Dice::new(seed_of(&format!("hst-daily/team/1/{day}")));
    let mut chars: Vec<usize> = (0..CHARS).filter(|c| ts.iter().all(|t| t.foe.0 != *c)).collect();
    d.shuffle(&mut chars);
    (0..TIERS).map(|t| (chars[t % chars.len()], d.below(COSTUMES))).collect()
}

/// F43: tier `t` of day `day` as a Team up lobby's doubles match: the tier's computer player and the day's second one,
/// both on the tier's override.
pub(super) fn team_setup_of(day: &str, t: usize) -> Option<Setup> {
    let tier = tiers(day).into_iter().nth(t)?;
    let (ch, co) = team_pairs(day)[t];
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
    /// Your character.
    pub you: usize,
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
    /// F43: a team's run (Team up's Daily challenge): both players' names, as its board entry shows them, and the
    /// teammate's character (`you` the host's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partner: Option<usize>,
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

/// The day's leaderboard as last read (shared with its read in the background).
#[derive(Debug, Default)]
pub(super) struct Board {
    pub day: String,
    pub list: Option<Vec<Entry>>,
    pub why: Option<String>,
    pub busy: bool,
    /// The day whose run went on the board (its save to be marked), and whose team run did.
    pub posted: Option<String>,
    pub posted_team: Option<String>,
}

/// The Daily challenge's state on this machine (`View::daily`).
#[derive(Clone, Debug, Default)]
pub struct Daily {
    /// Its page is up over the Online menu.
    pub open: bool,
    pub saved: Saved,
    /// A Daily challenge match was launched from here: its result comes back to the run.
    pub playing: bool,
    pub setup: Option<Setup>,
    /// Your character pick before the run starts.
    pub you: usize,
    pub board: Arc<Mutex<Board>>,
    /// F43: the team run's page is up over a Team up lobby (the host's): its matches' results go to the team run.
    pub team: bool,
    /// F54: the page is a Friends here co-op's: the day's team run, player 2 on this machine beside you.
    pub duo: bool,
    /// F54: player 2's character pick before the co-op run starts (`None`: the one after yours).
    pub mate: Option<usize>,
}

impl Daily {
    /// Today's run (a new one when the saved run is another day's): the saved one brought up to date.
    /// Returns an earlier day's run not yet on its board (ended, or under way when the game closed: lost), with its
    /// day, for the caller to post there.
    /// The team run (F43) the same way, beside it.
    fn today(&mut self, today: &str) -> Vec<(String, Run)> {
        let s = &mut self.saved;
        if s.id.is_empty() {
            s.id = format!("{:016x}", super::dice());
        }
        let (posted, posted_team) = {
            let b = self.board.lock().unwrap();
            (b.posted.clone(), b.posted_team.clone())
        };
        let mut left = Vec::new();
        if s.day != today {
            let old = std::mem::replace(&mut s.day, today.to_string());
            for (run, on) in [(s.run.take(), &posted), (s.team.take(), &posted_team)] {
                if let Some(r) = run.filter(|r| (r.over || r.playing) && !r.posted && on.as_deref() != Some(old.as_str())) {
                    left.push((old.clone(), Run { playing: false, over: true, ..r }));
                }
            }
        }
        for (run, on) in [(s.run.as_mut(), &posted), (s.team.as_mut(), &posted_team)] {
            let Some(r) = run else { continue };
            if r.playing {
                // a match under way when the game last closed: lost
                (r.playing, r.over) = (false, true);
            }
            if on.as_deref() == Some(today) {
                r.posted = true;
            }
        }
        if let Some(r) = &s.run {
            self.you = r.you;
        }
        left
    }

    /// The run's entry on the board.
    fn entry(&self, name: &str) -> Option<Entry> {
        self.saved.run.as_ref().map(|r| self.entry_of(r, name))
    }

    /// A run's entry: a team run (F43) under the team's names and its own id, so it stands beside the player's own.
    fn entry_of(&self, r: &Run, name: &str) -> Entry {
        let rating = (!r.ratings.is_empty()).then(|| (r.ratings.iter().map(|&x| x as u32).sum::<u32>() / r.ratings.len() as u32) as u16);
        let (name, id) = match &r.team {
            Some(t) => (t.clone(), team_id(&self.saved.id)),
            None => (name.chars().take(16).collect(), self.saved.id.clone()),
        };
        Entry { name, id, character: r.you as u8, partner: r.partner.map(|p| p as u8), tiers: r.cleared, games: r.games, rating }
    }

    /// The run the page shows: the team run on a Team up lobby's page, else your own.
    fn shown(&self) -> Option<&Run> {
        if self.team || self.duo { self.saved.team.as_ref() } else { self.saved.run.as_ref() }
    }
}

/// Reads day `day`'s board, or (`post`) puts the entry on it first, in the background.
/// F43: the board id of the team runs hosted by player `id`.
fn team_id(id: &str) -> String {
    format!("{id}t")
}

/// A team's name on the board: both players' names, cut short to fit.
fn team_name(a: &str, b: &str) -> String {
    let short = |n: &str| n.chars().take(7).collect::<String>();
    format!("{} & {}", short(a), short(b))
}

fn fetch(b: &Arc<Mutex<Board>>, day: &str, post: Option<Entry>) {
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
    let (b, day) = (b.clone(), day.to_string());
    board::spawn(async move {
        let (posting, team) = (post.is_some(), post.as_ref().is_some_and(|e| e.partner.is_some()));
        let r = match post {
            Some(e) => board::post(&day, e).await,
            None => board::board(&day).await,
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

    /// Today's run brought up; an earlier day's run left off its board (offline, or the game closed) put on that
    /// day's board.
    fn daily_today(&mut self) {
        let name = self.daily_name();
        let d = &mut self.net.daily;
        for (day, run) in d.today(&board::today()) {
            if cfg!(test) {
                continue;
            }
            let e = d.entry_of(&run, &name);
            board::spawn(async move {
                if let Err(e) = board::post(&day, e).await {
                    warn!("daily board {day}: {e}");
                }
            });
        }
    }

    /// The Online menu's Daily challenge bar: its page, today's run and board.
    pub(super) fn daily_open(&mut self, out: &mut Vec<Effect>) {
        self.net.daily.saved = load();
        self.daily_today();
        let d = &mut self.net.daily;
        save(&d.saved);
        d.duo = false;
        (d.open, self.sel) = (true, if d.saved.run.is_some() { PLAY_ROW } else { 0 });
        out.push(Effect::Sound(2));
        self.daily_refresh();
    }

    /// The board read again; a finished run not on it yet is put there first.
    fn daily_refresh(&mut self) {
        let name = self.daily_name();
        let d = &self.net.daily;
        let post = d.shown().filter(|r| r.over && !r.posted).map(|r| d.entry_of(r, &name));
        fetch(&d.board, &d.saved.day, post);
    }

    /// A press on the Daily challenge page: ↑↓ a row, ←→ your character (before the run starts), Play the next tier
    /// (or, the run over, read the board again), ○ or Back to the Online menu.
    pub(super) fn daily_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        super::step_rows(k, ROWS, &mut self.sel, out);
        let started = self.net.daily.shown().is_some();
        if self.sel == 0 && !started && (k.left || k.right || k.ok) {
            let d = &mut self.net.daily;
            d.you = if k.left { (d.you + CHARS - 1) % CHARS } else { (d.you + 1) % CHARS };
            return out.push(Effect::Sound(0));
        }
        if k.back || k.ok && self.sel == BACK_ROW {
            self.net.daily.open = false;
            self.sel = super::online::DAILY_ROW;
            // F53: opened from the Clubhouse's Daily tile: back there
            self.home_from_online(out);
            return out.push(Effect::Sound(1));
        }
        if k.ok && self.sel == PLAY_ROW {
            if self.net.daily.shown().is_some_and(|r| r.over) {
                self.daily_refresh();
                return out.push(Effect::Sound(0));
            }
            if self.net.daily.duo {
                return self.daily_duo_play(out);
            }
            self.daily_play(out);
        }
    }

    /// The run's next tier launched (the run started on the first).
    fn daily_play(&mut self, out: &mut Vec<Effect>) {
        self.daily_today();
        let d = &mut self.net.daily;
        let you = d.you;
        let run = d.saved.run.get_or_insert_with(|| Run { you, ..Run::default() });
        if run.over || run.cleared as usize >= TIERS {
            return out.push(Effect::Sound(1));
        }
        let t = tiers(&d.saved.day).swap_remove(run.cleared as usize);
        run.playing = true;
        let s = setup_of(&t);
        save(&d.saved);
        (d.playing, d.setup) = (true, Some(s.clone()));
        // your costume clear of the computer player's look
        let pick = (you, if t.foe == (you, 0) { 1 } else { 0 });
        self.challenge_launch(&s, pick, pick, out);
    }

    /// At the launch: a Daily challenge match's rules in the flags (its computer player's override), no earlier result
    /// waiting.
    pub(super) fn daily_flags(&self, a: Vec<String>) -> Vec<String> {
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
        if !self.net.daily.playing || self.screen == Screen::Playing {
            return false;
        }
        crate::play::match_stats::next::take();
        let r = save_game::take_result().map(|r| (r.winner == 0, [r.games[0][0].max(0) as u16, r.games[1][0].max(0) as u16], r.rating.map(|x| x[0].max(0) as u16)));
        self.daily_record(r);
        out.push(Effect::Sound(2));
        true
    }

    /// The match's result into the run: won, its games (yours first) and your Match Rating; `None`: left unfinished.
    /// F43: a team run's match back on the host's page over the lobby.
    fn daily_record(&mut self, r: Option<(bool, [u16; 2], Option<u16>)>) {
        let d = &mut self.net.daily;
        (d.playing, d.setup) = (false, None);
        if d.team {
            (self.screen, self.sel) = (Screen::Lobby, PLAY_ROW);
        } else {
            d.open = true;
            (self.screen, self.sel) = (Screen::Online, PLAY_ROW);
        }
        let Some(run) = (if d.team || d.duo { d.saved.team.as_mut() } else { d.saved.run.as_mut() }) else { return };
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
        if over {
            self.daily_refresh();
        }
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
        (self.screen, self.sel) = (Screen::Lobby, PLAY_ROW);
        self.daily_refresh();
    }

    /// A press on the team run's page: ↑↓ a row, Play lines the next tier up for the team (or, the run over, reads
    /// the board again), ○ or Lobby closes it for everyone.
    pub(super) fn daily_team_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        super::step_rows(k, ROWS, &mut self.sel, out);
        if k.back || k.ok && self.sel == BACK_ROW {
            return self.team_close(out);
        }
        if k.ok && self.sel == PLAY_ROW {
            if self.net.daily.saved.team.as_ref().is_some_and(|r| r.over) {
                self.daily_refresh();
                return out.push(Effect::Sound(0));
            }
            self.daily_team_play(out);
        }
    }

    /// The team run's next tier as the lobby's match (its setup kept for the run's wire), lined up.
    fn daily_team_play(&mut self, out: &mut Vec<Effect>) {
        self.daily_today();
        let d = &mut self.net.daily;
        let run = d.saved.team.as_ref();
        let next = run.map_or(0, |r| r.cleared as usize);
        let Some(s) = team_setup_of(&d.saved.day, next).filter(|_| !run.is_some_and(|r| r.over)) else { return out.push(Effect::Sound(1)) };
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

/// F54: Friends here's Daily challenge: the day's team run on this machine, player 2 on their own pad beside you.
impl Menu {
    /// The Clubhouse's Daily tile with Friends here: the page shows the day's team run (`Daily::duo`).
    pub(super) fn daily_duo_open(&mut self) {
        if !self.co_op() {
            return;
        }
        let d = &mut self.net.daily;
        d.duo = true;
        self.sel = if d.saved.team.is_some() { PLAY_ROW } else { 0 };
    }

    /// Player 2's character before the run: their pick, else the one after yours.
    pub(super) fn daily_mate(&self) -> usize {
        let d = &self.net.daily;
        d.mate.unwrap_or((d.you + 1) % CHARS)
    }

    /// A press from another device than player 1's on a co-op Daily page (true: taken): ✕ seats player 2, their ←→
    /// turn their character before the run starts, their ○ leaves the seat to a computer partner.
    pub(super) fn daily_duo_press(&mut self, dev: super::Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        let d = &self.net.daily;
        if self.screen != Screen::Online || !d.open || !d.duo || d.playing || !self.co_op() {
            return false;
        }
        if self.co_op_mate() != Some(dev) {
            if k.ok && self.co_op_joins(dev) {
                self.co_op_set_mate(Some(dev));
                out.push(Effect::Sound(2));
                return true;
            }
            return false;
        }
        let started = self.net.daily.shown().is_some();
        if k.back {
            self.co_op_set_mate(None);
            out.push(Effect::Sound(1));
        } else if (k.left || k.right) && !started {
            let to = if k.left { (self.daily_mate() + CHARS - 1) % CHARS } else { (self.daily_mate() + 1) % CHARS };
            self.net.daily.mate = Some(to);
            out.push(Effect::Sound(0));
        }
        true
    }

    /// The team run's next tier launched (the run started on the first): you on player 1's device, your partner on
    /// player 2's (nobody joined: a computer player), against the tier's computer pair.
    fn daily_duo_play(&mut self, out: &mut Vec<Effect>) {
        self.daily_today();
        let (name, mate) = (self.daily_name(), self.daily_mate());
        let d = &mut self.net.daily;
        let you = d.you;
        let run = d.saved.team.get_or_insert_with(|| Run { you, team: Some(team_name(&name, "Player 2")), partner: Some(mate), ..Run::default() });
        let (you, mate) = (run.you, run.partner.unwrap_or(mate));
        let next = run.cleared as usize;
        let Some(s) = team_setup_of(&d.saved.day, next).filter(|_| !run.over && next < TIERS) else { return out.push(Effect::Sound(1)) };
        run.playing = true;
        save(&d.saved);
        (d.playing, d.setup) = (true, Some(s.clone()));
        // each of you clear of the computer players' looks and of each other's
        let foes: Vec<(usize, usize)> = s.cpus.iter().map(|c| (c.character as usize, c.costume.map_or(0, usize::from))).collect();
        let clear = |ch: usize, taken: &[(usize, usize)]| (ch, (0..COSTUMES).find(|&k| !taken.contains(&(ch, k))).unwrap_or(0));
        let first = clear(you, &foes);
        let second = clear(mate, &[foes.as_slice(), &[first]].concat());
        self.challenge_launch(&s, first, second, out);
        self.seats[1] = self.co_op_mate();
    }
}

/// `HST_MENU=online-daily`: the page with today's run two tiers in and a sample board (nothing read or written).
pub(super) fn sample(m: &mut Menu) {
    let d = &mut m.net.daily;
    let _ = d.today(&board::today());
    d.saved.run = Some(Run { you: 6, cleared: 2, games: [6, 3], ratings: vec![84, 71], ..Run::default() });
    d.you = 6;
    let names = ["ACE-42", "Sunny Day", "MAYA", "netrusher", "Lobster", "K.O.", "deuce_bigalow", "Pip"];
    let mut list: Vec<Entry> = names
        .iter()
        .enumerate()
        .map(|(i, n)| Entry { name: n.to_string(), id: format!("sample{i}"), character: (i * 5 % CHARS) as u8, partner: None, tiers: (5 - i.min(9) / 2) as u8, games: [20 - i as u16, 4 + i as u16], rating: Some(95 - 3 * i as u16) })
        .collect();
    list.push(d.entry("You").map(|e| Entry { id: d.saved.id.clone(), ..e }).unwrap());
    *d.board.lock().unwrap() = Board { day: d.saved.day.clone(), list: Some(board::ranked(list)), ..Board::default() };
    (d.open, m.sel) = (true, PLAY_ROW);
}

// ---- drawn ----

/// The Online menu's Daily challenge bar (a mode bar in its own colour).
pub(super) fn bar(d: &mut Draw, on: bool, [x, y, w, h]: [f32; 4], words: &str) {
    let fill = if on { BAR_FILL } else { BAR_FILL.map(|c| c * 0.7) };
    d.pill_at([x, y, w, h], [INK, if on { WHITE } else { [90.0; 3] }, fill], if on { 128.0 } else { 90.0 });
    let start = d.out.len();
    d.label(words, x + w / 2.0, y + h * 0.09, h * 0.8, w - h, if on { WHITE } else { [100.0; 3] });
    if !on {
        d.out[start..].iter_mut().for_each(|q| q.alpha = 90.0);
    }
}

/// The YYYYMMDD day as YYYY-MM-DD.
fn dashed(day: &str) -> String {
    match (day.get(..4), day.get(4..6), day.get(6..)) {
        (Some(y), Some(m), Some(dd)) => format!("{y}-{m}-{dd}"),
        _ => day.into(),
    }
}

fn char_name(c: usize) -> &'static str {
    CHAR_NAMES.get(c).copied().unwrap_or("?")
}

/// The Daily challenge page: the day's tiers and your run beside the leaderboard (stacked on a narrow view). F43: over a
/// Team up lobby, the team run's (two computer players a tier).
pub(super) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    d.frame(8, super::WALL);
    let (top, foot) = home::span(&m.grid);
    let [x, y, w, h] = [m.grid.view[0] + 20.0, top, m.grid.view[2] - m.grid.view[0] - 40.0, foot - top];
    let dl = &m.net.daily;
    let wide = w >= 600.0;
    let lw = if wide { (w * 0.48).min(360.0) } else { w.min(420.0) };
    let lx = if wide { x + (w - lw - 20.0 - (w - lw - 20.0).min(320.0)) / 2.0 } else { x + (w - lw) / 2.0 };
    d.outlined(|d| d.text("Daily challenge", lx, y, 24.0, WHITE));
    d.outlined(|d| fit_text(d, &dashed(&dl.saved.day), lx + lw - 90.0, y + 6.0, 13.0, 90.0, GOLD));
    // F54: a Friends here page plays the team run as a Team up lobby's does
    let about = match dl.team || dl.duo {
        true => "Doubles against two computer players a tier, the same for every team today. One loss ends the run. One team run a day.",
        false => "The same for every player today. Every tier is hard; one loss ends the run. One run a day.",
    };
    para(d, about, lx, y + 30.0, lw, 12.0, 2, WHITE);
    let run = dl.shown();
    let ts = tiers(&dl.saved.day);
    let pairs = team_pairs(&dl.saved.day);
    let pitch = if wide { 30.0 } else { 24.0 };
    let ty = y + 66.0;
    for (i, t) in ts.iter().enumerate() {
        let ry = ty + pitch * i as f32;
        let cleared = run.is_some_and(|r| (r.cleared as usize) > i);
        let next = run.is_none_or(|r| !r.over && r.cleared as usize == i);
        let lost = run.is_some_and(|r| r.over && r.cleared as usize == i);
        let fill = if cleared { [70.0, 100.0, 70.0] } else if lost { [110.0, 48.0, 44.0] } else if next { [128.0, 116.0, 50.0] } else { OFF };
        let rh = pitch - 4.0;
        d.box3([lx, ry, lw, rh], rh / 2.0, [Some(INK), Some(if next { WHITE } else { [70.0; 3] }), Some(fill)], 128.0);
        let ink = if next { INK } else { WHITE };
        let rank = super::gauntlet::rank_name(t.over.rank.unwrap_or(0));
        let foes = if dl.team || dl.duo { format!("{} & {}", char_name(t.foe.0), char_name(pairs[i].0)) } else { char_name(t.foe.0).to_string() };
        let line = format!("{}  {foes}  {}  {}", i + 1, rank, letters(&t.over));
        fit_text(d, &line, lx + 12.0, ry + (rh - 13.0) / 2.0, 13.0, lw - 70.0, ink);
        let tag = if cleared { "WON" } else if lost { "LOST" } else if next && run.is_some() { "NEXT" } else { "" };
        let tw = d.width(tag, 11.0);
        d.text(tag, lx + lw - 12.0 - tw, ry + (rh - 11.0) / 2.0, 11.0, ink);
    }
    // the rows: your character, Play, Back
    let ry0 = ty + pitch * TIERS as f32 + 8.0;
    let you = run.map_or(dl.you, |r| r.you);
    let play = match run {
        Some(r) if r.over => "Refresh the leaderboard".to_string(),
        Some(r) => format!("Play tier {}", r.cleared + 1),
        None => "Start the run".into(),
    };
    let mate = m.co_op_mate().is_some();
    let first = match (dl.team, run) {
        (false, Some(r)) if dl.duo => format!("{} & {}", char_name(r.you), char_name(r.partner.unwrap_or_default())),
        (false, None) if dl.duo => format!("<  {}  >  &  {}", char_name(you), if mate { char_name(m.daily_mate()) } else { "Computer" }),
        (true, Some(r)) => format!("Team: {}", r.team.as_deref().unwrap_or_default()),
        (true, None) => "Team: the lobby's first two players".into(),
        (false, Some(_)) => format!("Playing as {}", char_name(you)),
        (false, None) => format!("<  {}  >", char_name(you)),
    };
    let rows = [first, play, if dl.team { "Lobby" } else { "Back" }.into()];
    for (i, words) in rows.iter().enumerate() {
        let on = i == m.sel;
        let rect = [lx, ry0 + 36.0 * i as f32, lw, 30.0];
        d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
        d.label(words, rect[0] + rect[2] / 2.0, rect[1] + 7.0, 15.0, rect[2] - 14.0, if on { INK } else { WHITE });
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
        if on {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [rect[0] - 56.0 + hand_x, rect[1] - 1.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
    let (bx, by, bw, bh) = if wide {
        let bx = lx + lw + 20.0;
        (bx, y, (x + w - bx).min(320.0), h)
    } else {
        let by = ry0 + 36.0 * ROWS as f32 + 6.0;
        (lx, by, lw, (y + h - by).max(0.0))
    };
    leaderboard(d, m, [bx, by, bw, bh]);
    let status = match run {
        Some(r) if r.over => format!("Run over: {} of {TIERS} tiers, games {}-{}.", r.cleared, r.games[0], r.games[1]),
        Some(r) => format!("{} of {TIERS} tiers cleared, games {}-{}. Leaving a match counts as a loss.", r.cleared, r.games[0], r.games[1]),
        None if dl.team => "Start lines tier 1 up for the lobby: the first two players against the computer.".into(),
        None if dl.duo && mate => "Pick your players with left and right, each on your own controller, then start.".into(),
        None if dl.duo => "Player 2: press OK on another controller to be your partner, or a computer player is.".into(),
        None => "Pick your player with left and right, then start: it's yours for the whole run.".into(),
    };
    d.info(&status);
}

/// The day's leaderboard in `[x, y, w, h]`: place, name, character, tiers, games, rating; your place under it when
/// it's off the rows shown.
fn leaderboard(d: &mut Draw, m: &Menu, [x, y, w, h]: [f32; 4]) {
    if h < 60.0 || w < 160.0 {
        return;
    }
    let b = m.net.daily.board.lock().unwrap();
    d.outlined(|d| d.text("Leaderboard", x, y, 18.0, WHITE));
    let pitch = 20.0;
    let shown = (((h - 52.0) / pitch).floor().max(0.0) as usize).min(12);
    let note = match (&b.list, &b.why, b.busy) {
        (Some(l), _, _) if !l.is_empty() => None,
        (_, _, true) => Some("Reading the leaderboard...".to_string()),
        (_, Some(why), _) => Some(format!("Couldn't read the leaderboard: {why}")),
        _ => Some("Nobody has finished today's run yet.".to_string()),
    };
    let (Some(list), None) = (&b.list, note.as_ref()) else {
        para(d, note.as_deref().unwrap_or_default(), x, y + 30.0, w, 12.0, 4, WHITE);
        return;
    };
    let me = &m.net.daily.saved.id;
    let team = team_id(me);
    let mine = |e: &Entry| &e.id == me || e.id == team;
    let row = |d: &mut Draw, place: usize, e: &Entry, ry: f32| {
        let mine = mine(e);
        if mine {
            d.box3([x - 4.0, ry - 2.0, w + 8.0, pitch - 2.0], 6.0, [None, None, Some([60.0, 54.0, 24.0])], 128.0);
        }
        let ink = if mine { GOLD } else { WHITE };
        d.text(&format!("{place}"), x, ry, 12.0, ink);
        fit_text(d, &e.name, x + 26.0, ry, 12.0, w * 0.34, ink);
        let who = match e.partner {
            Some(p) => format!("{} & {}", char_name(e.character as usize), char_name(p as usize)),
            None => char_name(e.character as usize).to_string(),
        };
        fit_text(d, &who, x + 30.0 + w * 0.34, ry, 12.0, w * 0.2, ink);
        let rating = e.rating.map_or("-".into(), |r| r.to_string());
        let stats = format!("{}/{TIERS}  {}-{}  {rating}", e.tiers, e.games[0], e.games[1]);
        let sw = d.width(&stats, 12.0).min(w * 0.4);
        fit_text(d, &stats, x + w - sw, ry, 12.0, w * 0.4, ink);
    };
    let head = "TIERS  GAMES  RATING";
    let hw = d.width(head, 10.0).min(w * 0.45);
    d.outlined(|d| fit_text(d, head, x + w - hw, y + 26.0, 10.0, w * 0.45, WHITE));
    for (i, e) in list.iter().take(shown).enumerate() {
        row(d, i + 1, e, y + 42.0 + pitch * i as f32);
    }
    if let Some(at) = list.iter().position(|e| if m.net.daily.team || m.net.daily.duo { e.id == team } else { &e.id == me }).filter(|&at| at >= shown) {
        row(d, at + 1, &list[at], y + 46.0 + pitch * shown as f32);
    }
}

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

    /// The Online menu's Daily challenge row opens the page; ←→ pick your player, Start launches tier 1 with its
    /// override in the flags; back from the match unfinished, the run is over and the page up again; ○ goes back.
    #[test]
    fn daily_challenge_page_launch_and_back() {
        use super::super::Dev;
        let press = |f: fn(&mut Press)| {
            let mut k = Press::default();
            f(&mut k);
            k
        };
        let net = super::super::online::View { cfg: Some(crate::net::Online::default()), ..Default::default() };
        let mut m = Menu { screen: Screen::Online, sel: super::super::online::DAILY_ROW, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
        m.step(Dev::Keys, press(|k| k.ok = true));
        assert!(m.net.daily.open && m.sel == 0);
        m.step(Dev::Keys, press(|k| k.right = true));
        m.step(Dev::Keys, press(|k| k.right = true));
        assert_eq!(m.net.daily.you, 2);
        m.step(Dev::Keys, press(|k| k.down = true));
        let out = m.step(Dev::Keys, press(|k| k.ok = true));
        assert!(out.contains(&Effect::Launch), "{out:?}");
        assert_eq!((m.screen, m.net.daily.playing, m.doubles), (Screen::Playing, true, false));
        let t = &tiers(&m.net.daily.saved.day)[0];
        let a = m.daily_flags(m.args(&[]));
        assert_eq!(crate::play::challenge_setup::Flags::from_args(&a).cpus[1], t.over);
        assert!(a.contains(&"--singles".to_string()));
        m.screen = Screen::Main;
        let mut out = Vec::new();
        assert!(m.daily_frame(&mut out));
        let r = m.net.daily.saved.run.clone().unwrap();
        assert_eq!((r.you, r.cleared, r.over, m.screen, m.net.daily.open), (2, 0, true, Screen::Online, true));
        assert!(!m.daily_frame(&mut out), "taken once");
        m.step(Dev::Keys, press(|k| k.back = true));
        assert_eq!((m.screen, m.sel, m.net.daily.open), (Screen::Online, super::super::online::DAILY_ROW, false));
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
        let e = m.net.daily.entry_of(&r, "Ann");
        assert_eq!((e.name.as_str(), e.character, e.partner, e.tiers, e.rating), ("Ann & Bo", 3, Some(5), 1, Some(80)), "the team kept from its first tier");
        assert_eq!(e.id, team_id(&m.net.daily.saved.id));
        assert_ne!(e.id, m.net.daily.saved.id, "beside the player's own entry");
        m.net.daily.board.lock().unwrap().posted_team = Some("20261201".into());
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
        assert_eq!(left.into_iter().map(|(day, r)| (day, r.over, r.you)).collect::<Vec<_>>(), [("20261201".into(), true, 1)], "yesterday's run left off its board goes on it");
        d.saved.run = Some(Run { you: 1, over: true, posted: true, ..Run::default() });
        assert_eq!(d.today("20261203"), [], "a posted run isn't posted again");
    }
}
