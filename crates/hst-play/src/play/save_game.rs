//! M193: match saves. A save is the match's setup (who sits where, the characters, costumes, hands, handicaps, court,
//! umpire, length, the mods with their versions, the rules and the match rate), the game build and the mode, plus the
//! match state from the start of the point being played (`snapshot::encode`, the state a netplay resync sends:
//! generators included, so the match goes on exactly as it would have).
//!
//! While a match plays, [`PointStart`] keeps the latest point's start as the instant replay's serve set-up kept it
//! (only read, so a match that's never saved plays as before). [`capture`] turns it into a [`MatchSave`]; [`Saves`]
//! keeps them in the user data dir, one per line-up and mode (a new one replaces it), the newest [`KEEP`]. To resume:
//! [`Head::check`] (the build, rules and mods must be the ones it was saved with), [`Setup::insert`] (or the save's
//! own [`Setup::flags`] through the menus' match start), the match's setup, then [`resume`].

use super::{Game, Pads, instant_replay, snapshot};
use crate::mods::MatchMod;
use crate::mods_court::MatchCourt;
use crate::mods_umpire::MatchUmpire;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Saves kept, newest first.
pub const KEEP: usize = 5;

/// A save file's first bytes.
const MAGIC: &[u8; 8] = b"HSTSAVE1";

pub fn plugin(app: &mut App) {
    app.init_resource::<PointStart>().add_systems(FixedUpdate, keep.after(instant_replay::run));
    app.add_systems(PreUpdate, resume_next);
    app.add_systems(FixedUpdate, note_result.after(instant_replay::run));
}

/// F8: how a match that was played to its end finished: the winning side (0: match slot 0's, with 2 in doubles) and
/// each side's sets and games by set. The tournament takes it once the menu is back ([`take_result`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchResult {
    pub winner: usize,
    pub sets: [i32; 2],
    pub games: [[i32; 5]; 2],
    /// F24: each side's Match Rating (the stats screen's, 0..100), once the match's stats are in.
    #[serde(default)]
    pub rating: Option<[i32; 2]>,
}

static RESULT: std::sync::Mutex<Option<MatchResult>> = std::sync::Mutex::new(None);

/// F8: the last match's result, once (`None`: it wasn't played to the end, or was taken already).
pub fn take_result() -> Option<MatchResult> {
    RESULT.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// B837: the last match's result, left in place (the result screen's menu reads who won).
pub fn peek_result() -> Option<MatchResult> {
    *RESULT.lock().unwrap_or_else(|e| e.into_inner())
}

/// F8: forgets a result nobody took (a match is about to start).
pub fn clear_result() {
    take_result();
}

/// After each tick: once the match is over, its result (read only).
fn note_result(g: Option<Res<Game>>) {
    let Some(g) = g else { return };
    let s = &g.score;
    if !s.match_over {
        return;
    }
    let rating = g.match_stats.result.as_ref().map(|t| [t.rows[0][8] as i32, t.rows[1][8] as i32]);
    let r = MatchResult { winner: (s.sets[1] > s.sets[0]) as usize, sets: s.sets, games: s.set_games.map(|g| std::array::from_fn(|i| g.get(i).copied().unwrap_or(0))), rating };
    *RESULT.lock().unwrap_or_else(|e| e.into_inner()) = Some(r);
}

/// F8: the tournament in progress, kept between its matches as text (`saves/tournament.cup`; in the browser the
/// page's storage). One at a time: a new one replaces it.
pub mod cup {
    use super::{Saves, disk};
    use std::path::PathBuf;

    fn path() -> (PathBuf, PathBuf) {
        let dir = Saves::user().dir;
        (dir.join("tournament.cup"), dir)
    }

    pub fn write(text: &str) -> Result<(), String> {
        let (path, dir) = path();
        disk::put(&dir, &path, text.as_bytes())
    }

    /// The saved tournament's text (`None`: there is none).
    pub fn read() -> Option<String> {
        let b = disk::get(&path().0).ok()?;
        String::from_utf8(b).ok().filter(|t| !t.trim().is_empty())
    }

    pub fn clear() {
        let (path, dir) = path();
        disk::remove(&dir, &path);
    }
}

/// F7: Gauntlet mode's text (the run under way and the best run), kept between matches as `saves/gauntlet.json`; in
/// the browser the page's storage.
pub mod gauntlet {
    use super::{Saves, disk};
    use std::path::PathBuf;

    fn path() -> (PathBuf, PathBuf) {
        let dir = Saves::user().dir;
        (dir.join("gauntlet.json"), dir)
    }

    pub fn write(text: &str) -> Result<(), String> {
        let (path, dir) = path();
        disk::put(&dir, &path, text.as_bytes())
    }

    /// The saved text (`None`: nothing saved yet).
    pub fn read() -> Option<String> {
        let b = disk::get(&path().0).ok()?;
        String::from_utf8(b).ok().filter(|t| !t.trim().is_empty())
    }
}

/// F41: the Daily challenge's text (this player's id, the day's run), kept as `saves/daily.json`; in the browser the
/// page's storage.
pub mod daily {
    use super::{Saves, disk};
    use std::path::PathBuf;

    fn path() -> (PathBuf, PathBuf) {
        let dir = Saves::user().dir;
        (dir.join("daily.json"), dir)
    }

    pub fn write(text: &str) -> Result<(), String> {
        let (path, dir) = path();
        disk::put(&dir, &path, text.as_bytes())
    }

    /// The saved text (`None`: nothing saved yet).
    pub fn read() -> Option<String> {
        let b = disk::get(&path().0).ok()?;
        String::from_utf8(b).ok().filter(|t| !t.trim().is_empty())
    }
}

/// F12: Challenge mode's progress (rank, match states, losses, owned items, bags), kept as `saves/challenge.json`;
/// in the browser the page's storage.
pub mod challenge {
    use super::{Saves, disk};
    use std::path::PathBuf;

    fn path() -> (PathBuf, PathBuf) {
        let dir = Saves::user().dir;
        (dir.join("challenge.json"), dir)
    }

    pub fn write(text: &str) -> Result<(), String> {
        let (path, dir) = path();
        disk::put(&dir, &path, text.as_bytes())
    }

    /// The saved text (`None`: nothing saved yet).
    pub fn read() -> Option<String> {
        let b = disk::get(&path().0).ok()?;
        String::from_utf8(b).ok().filter(|t| !t.trim().is_empty())
    }
}

/// F23: the career stats per player name, kept as `saves/career.json`; in the browser the page's storage.
pub mod career {
    use super::{Saves, disk};
    use std::path::PathBuf;

    fn path() -> (PathBuf, PathBuf) {
        let dir = Saves::user().dir;
        (dir.join("career.json"), dir)
    }

    pub fn write(text: &str) -> Result<(), String> {
        let (path, dir) = path();
        disk::put(&dir, &path, text.as_bytes())
    }

    /// The saved text (`None`: nothing saved yet).
    pub fn read() -> Option<String> {
        let b = disk::get(&path().0).ok()?;
        String::from_utf8(b).ok().filter(|t| !t.trim().is_empty())
    }
}

/// M195: a save the menu chose to resume, put into the next match once it's set up ([`resume_next`]).
static NEXT: std::sync::Mutex<Option<MatchSave>> = std::sync::Mutex::new(None);

/// M195: the next match to start resumes `save` (the menu starts it from the save's setup).
pub fn resume_in_next(save: MatchSave) {
    *NEXT.lock().unwrap_or_else(|e| e.into_inner()) = Some(save);
}

/// M195: once the match is set up (after every start-up system), the save waiting for it goes in.
fn resume_next(w: &mut World) {
    if !w.contains_resource::<Game>() {
        return;
    }
    let Some(save) = NEXT.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    if let Err(e) = resume(w, &save) {
        warn!("couldn't resume the saved match (it starts from its first point): {e}");
    }
}

/// The latest point's start outside an instant replay (a replay puts an older point's start back: a save then
/// still picks up from the newest point).
#[derive(Resource, Default)]
pub struct PointStart(Option<Arc<snapshot::Snapshot>>);

/// After each tick: the serve set-up's state, once it's a new one and no replay plays.
fn keep(w: &mut World) {
    let Some(g) = w.get_resource::<Game>() else { return };
    if g.instant.replaying || instant_replay::playing(w) {
        return;
    }
    let Some(s) = instant_replay::serve(w) else { return };
    let mut k = w.resource_mut::<PointStart>();
    if !k.0.as_ref().is_some_and(|o| Arc::ptr_eq(o, &s)) {
        k.0 = Some(s);
    }
}

/// Where the match is played.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Local,
    Online,
}

/// A mod in the match, as installed when it was saved.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ModPin {
    /// Its folder's name (`mods::Mod::folder`).
    pub folder: String,
    pub dir: PathBuf,
    /// Its `mod.json` version (`modstore::version`).
    pub version: String,
}

impl ModPin {
    pub fn of(dir: &Path) -> Self {
        let folder = dir.file_name().map_or_else(|| dir.display().to_string(), |n| n.to_string_lossy().to_string());
        ModPin { folder, dir: dir.to_path_buf(), version: crate::modstore::version(dir) }
    }

    /// Still installed, at the same version.
    pub fn unchanged(&self) -> bool {
        crate::modfs::is_file(&self.dir.join("mod.json")) && crate::modstore::version(&self.dir) == self.version
    }
}

/// What the match was set up with.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Setup {
    pub singles: bool,
    /// Characters and costumes (the costume is also a computer player's strength), by match player.
    pub chars: Vec<usize>,
    pub outfits: Vec<usize>,
    /// Seats 1P..4P with a person at them (the rest are the computer).
    pub humans: [bool; 4],
    /// The hand toggle and handicap (K23: a `--handicap` word; old saves' weights read as Footwork down), by match player.
    pub swap_hands: [bool; 4],
    pub handicaps: [crate::grades::Handicap; 4],
    pub court: usize,
    pub stage: Option<u32>,
    pub umpire: u8,
    pub sets: i32,
    pub games: i32,
    /// Character mods by match player, and the court's and umpire's.
    pub mods: Vec<Option<ModPin>>,
    pub court_mod: Option<ModPin>,
    pub umpire_mod: Option<ModPin>,
    /// The release whose rules it plays (`rules_choice::chosen`) and its ticks a second.
    pub rules: u8,
    pub hz: u32,
    /// The flags the match was started with (the menus' match start), when the caller gave them.
    pub flags: Vec<String>,
    /// M199: an online match's lobby as it played (the host's lobby offers the save again from it).
    pub lobby: Option<Lobby>,
}

/// M199: an online match's lobby as it played: its seats (who sat where, with which pick), court, rules and names, and
/// each guest's player id by peer (`net::player`), which a lobby kept only in memory: a player coming back on a new
/// connection is known by it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Lobby {
    pub room: crate::net::Room,
    pub ids: std::collections::BTreeMap<String, String>,
}

impl Lobby {
    /// The lobby `room` as kept: its line-up and settings, without what only mattered live (an offer, pings, places).
    pub fn of(room: &crate::net::Room) -> Self {
        let room = crate::net::Room { resume: None, live: Default::default(), ping: Default::default(), ..room.clone() };
        Lobby { ids: room.ids.clone(), room }
    }

    /// The lobby again, its players' ids back in it.
    pub fn room(&self) -> crate::net::Room {
        crate::net::Room { ids: self.ids.clone(), ..self.room.clone() }
    }
}

impl Setup {
    /// The match in `w` as it was set up.
    pub fn of(w: &World, flags: Vec<String>) -> Option<Self> {
        let args = w.get_resource::<crate::Args>()?;
        let n = w.get_resource::<Game>()?.players.len();
        let mut humans = [false; 4];
        // the seats as set (autoplay plays them all, but they stay the line-up's), else who the pads made human
        match w.get_resource::<Pads>() {
            Some(Pads { seats: Some(s), .. }) => humans = *s,
            Some(p) => (0..n).filter_map(|i| p.slot_of(i, n)).for_each(|s| humans[s] = true),
            None => {}
        }
        let mods = w.get_resource::<MatchMod>().map_or_else(Vec::new, |m| m.0.iter().map(|m| m.as_ref().map(|m| ModPin::of(&m.dir))).collect());
        Some(Setup {
            singles: args.singles,
            chars: args.chars.clone(),
            outfits: args.outfits.clone(),
            humans,
            swap_hands: w.get_resource::<super::hand_swap::SwapHands>().map_or([false; 4], |s| s.0),
            handicaps: w.get_resource::<super::handicap::Handicaps>().map_or_else(Default::default, |h| h.0),
            court: args.court,
            stage: args.stage,
            umpire: args.umpire,
            sets: args.sets,
            games: args.games,
            mods,
            court_mod: w.get_resource::<MatchCourt>().map(|c| ModPin::of(&c.0.dir)),
            umpire_mod: w.get_resource::<MatchUmpire>().map(|u| ModPin::of(&u.0.dir)),
            rules: crate::rules_choice::chosen(),
            hz: w.get_resource::<crate::match_speed::MatchHz>().map_or(60, |h| h.0),
            flags,
            lobby: None,
        })
    }

    /// Who plays it: one save per line-up and mode.
    pub fn line_up(&self) -> String {
        let mods: Vec<_> = self.mods.iter().map(|m| m.as_ref().map_or("", |m| m.folder.as_str())).collect();
        format!("{} {:?} {:?} {:?} {:?}", if self.singles { "singles" } else { "doubles" }, self.humans, self.chars, self.outfits, mods)
    }

    /// Every mod it needs, installed at the version it was saved with.
    pub fn mods_unchanged(&self) -> bool {
        self.mods.iter().flatten().chain(&self.court_mod).chain(&self.umpire_mod).all(ModPin::unchanged)
    }

    /// The resources the match's setup reads, for this line-up (`base`: the disc and what a save doesn't hold).
    /// Mods are read from their folders (a changed one refuses: [`Head::check`] first).
    pub fn insert(&self, w: &mut World, base: &crate::Args) -> Result<(), String> {
        let mut mm = MatchMod::default();
        for (i, m) in self.mods.iter().enumerate() {
            if let Some(m) = m {
                mm.set(i, crate::mods::read(&m.dir)?);
            }
        }
        if !mm.0.is_empty() {
            w.insert_resource(mm);
        }
        if let Some(c) = &self.court_mod {
            w.insert_resource(MatchCourt(crate::mods_court::read(&c.dir)?));
        }
        if let Some(u) = &self.umpire_mod {
            w.insert_resource(MatchUmpire(crate::mods_umpire::read(&u.dir)?));
        }
        let args = crate::Args {
            singles: self.singles,
            chars: self.chars.clone(),
            outfits: self.outfits.clone(),
            court: self.court,
            stage: self.stage,
            umpire: self.umpire,
            sets: self.sets,
            games: self.games,
            play: true,
            iso: base.iso.clone(),
            archives: base.archives.clone(),
            shot: base.shot.clone(),
            shot_at: base.shot_at,
            radius: base.radius,
            ball: base.ball,
            viewer: None,
            sound: base.sound.clone(),
            music: base.music,
            pads: base.pads,
        };
        w.insert_resource(args);
        let pads = w.get_resource::<Pads>().map(|p| Pads { seats: Some(self.humans), ..p.clone() });
        w.insert_resource(pads.unwrap_or_else(|| Pads { seats: Some(self.humans), ..default() }));
        w.insert_resource(super::hand_swap::SwapHands(self.swap_hands));
        w.insert_resource(super::handicap::Handicaps(self.handicaps));
        Ok(())
    }
}

/// The score where it picks up, for a save's card.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Summary {
    pub sets: [i32; 2],
    pub games: [i32; 2],
    pub points: [i32; 2],
    pub tiebreak: bool,
    pub deuce: bool,
    pub advantage: bool,
    /// The player serving.
    pub server: i32,
    /// M195: each finished set's games, by team.
    pub set_games: Vec<[i32; 2]>,
}

impl Summary {
    /// Team `t`'s points as called: 0 15 30 40, AD on advantage (a tiebreak's as counted).
    pub fn call(&self, t: usize) -> String {
        let p = self.points[t];
        match p {
            _ if self.tiebreak => p.to_string(),
            0..=3 => ["0", "15", "30", "40"][p as usize].to_string(),
            _ => "AD".into(),
        }
    }

    /// The points as "30-15" (team 0's first).
    pub fn points_line(&self) -> String {
        format!("{}-{}", self.call(0), self.call(1))
    }

    /// The finished sets and this one's games, "6-4 4-2".
    pub fn games_line(&self) -> String {
        self.set_games.iter().chain([&self.games]).map(|g| format!("{}-{}", g[0], g[1])).collect::<Vec<_>>().join(" ")
    }
}

/// What a save's card and its check read (any build's file reads this far).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Head {
    /// The game build it was saved in (`handshake::build`).
    pub build: String,
    pub mode: Mode,
    /// Seconds since 1970 when it was saved.
    pub saved: u64,
    pub setup: Setup,
    pub summary: Summary,
}

/// Why a save won't load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A mod it played with is gone or has another version.
    Mods,
    /// Saved under another release's rules or match rate.
    Rules,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Refusal::Mods => f.write_str("Mods changed"),
            Refusal::Rules => f.write_str("Rules changed"),
        }
    }
}

impl Head {
    /// Whether this build, with the mods installed now, can resume it.
    pub fn check(&self) -> Result<(), Refusal> {
        self.check_in(crate::rules_choice::chosen(), crate::match_speed::MatchHz::now().0)
    }

    fn check_in(&self, rules: u8, hz: u32) -> Result<(), Refusal> {
        // B805: another build's save is offered too (its state usually still reads); `resume` falls back to a fresh
        // match from its setup when it doesn't
        if self.setup.rules != rules || self.setup.hz != hz {
            return Err(Refusal::Rules);
        }
        if !self.setup.mods_unchanged() {
            return Err(Refusal::Mods);
        }
        Ok(())
    }

    /// Its file's name in [`Saves`]: one per line-up and mode.
    fn file(&self) -> String {
        format!("{:016x}.sav", snapshot::fnv(&format!("{:?} {}", self.mode, self.setup.line_up())))
    }
}

/// A saved match.
#[derive(Clone, Debug)]
pub struct MatchSave {
    pub head: Head,
    /// `snapshot::encode` of the state at the point's start.
    pub state: Vec<u8>,
}

impl MatchSave {
    pub fn to_bytes(&self) -> Vec<u8> {
        let head = serde_json::to_vec(&self.head).unwrap();
        [&MAGIC[..], &(head.len() as u32).to_le_bytes(), &head, &self.state].concat()
    }

    pub fn from_bytes(b: &[u8]) -> Result<Self, String> {
        let (head, rest) = split(b)?;
        Ok(MatchSave { head: serde_json::from_slice(head).map_err(|e| format!("not a save: {e}"))?, state: rest.to_vec() })
    }

    /// Its head only (a file of any build).
    pub fn head_of(b: &[u8]) -> Result<Head, String> {
        serde_json::from_slice(split(b)?.0).map_err(|e| format!("not a save: {e}"))
    }
}

fn split(b: &[u8]) -> Result<(&[u8], &[u8]), String> {
    let rest = b.strip_prefix(&MAGIC[..]).ok_or("not a save")?;
    let n = rest.get(..4).ok_or("not a save")?;
    let n = u32::from_le_bytes(n.try_into().unwrap()) as usize;
    let rest = &rest[4..];
    if rest.len() < n {
        return Err("a save cut short".into());
    }
    Ok(rest.split_at(n))
}

/// The match in `w` as a save: its setup and the state at the current point's start. `None` with no match, before
/// its first point is set up, or once it's over.
pub fn capture(w: &mut World, mode: Mode, flags: Vec<String>) -> Option<MatchSave> {
    let mut setup = Setup::of(w, flags)?;
    // M199: an online match keeps its lobby, for the host's lobby to offer it again
    if mode == Mode::Online {
        setup.lobby = w.get_resource::<super::netplay::Netplay>().map(|np| Lobby::of(&np.room));
    }
    if w.resource::<Game>().score.match_over {
        return None;
    }
    let start = if w.resource::<Game>().instant.replaying || instant_replay::playing(w) { w.get_resource::<PointStart>().and_then(|k| k.0.clone()) } else { instant_replay::serve(w) }?;
    // the state as the point started: put back, encoded, and the match as it is now put back again
    let now = snapshot::save(w);
    snapshot::restore(w, &start);
    let s = &w.resource::<Game>().score;
    let set_games = (0..(s.set.max(0) as usize).min(s.set_games[0].len())).map(|k| [s.set_games[0][k], s.set_games[1][k]]).collect();
    let summary = Summary { sets: s.sets, games: s.games, points: s.points, tiebreak: s.tiebreak, deuce: s.deuce, advantage: s.advantage, server: s.server, set_games };
    let state = snapshot::encode(w);
    snapshot::restore(w, &now);
    let saved = (hst_base::bug_record::unix_micros() / 1_000_000).max(0) as u64;
    Some(MatchSave { head: Head { build: crate::handshake::build().to_string(), mode, saved, setup, summary }, state })
}

/// Puts a save's state into the match `w` just set up from its [`Setup`]: the match picks up at the point's start.
/// B805: a state that doesn't read (another build's, or a damaged file) leaves the match as it was set up: it starts
/// from its first point instead.
pub fn resume(w: &mut World, save: &MatchSave) -> Result<(), String> {
    let fresh = snapshot::save(w);
    if let Err(e) = snapshot::decode(w, &save.state) {
        snapshot::restore(w, &fresh);
        return Err(e);
    }
    at_point_start(w);
    Ok(())
}

/// The match in `w` is at a point's start (a save's state just put in): the serve set-up the instant replay and the
/// next save go from.
pub fn at_point_start(w: &mut World) {
    let s = Arc::new(snapshot::save(w));
    instant_replay::set_serve(w, Some(s.clone()));
    if let Some(mut k) = w.get_resource_mut::<PointStart>() {
        k.0 = Some(s);
    }
}

/// M198: the flags the running match was started with (the menus' match start, `match_mode`): Save and Quit keeps
/// them as the save's [`Setup::flags`], so Continue can start the match again from them.
#[derive(Resource, Clone, Debug, Default)]
pub struct StartFlags(pub Vec<String>);

/// A save on disk (in the browser: in the page's storage, under the same path).
#[derive(Clone, Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub head: Head,
}

/// The saves folder.
pub struct Saves {
    dir: PathBuf,
}

impl Saves {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Saves { dir: dir.into() }
    }

    /// The user's: `saves/` in the game's data folder; in the browser the page's storage (M198). M194: the folder the
    /// settings are in (`store`: `HST_DATA` too, as `tools/shot.sh` sets it).
    pub fn user() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        return Saves::new(crate::store::file("saves"));
        #[cfg(target_arch = "wasm32")]
        Saves::new("saves")
    }

    /// Writes `s` in place of its line-up's save, then drops all but the newest [`KEEP`].
    pub fn write(&self, s: &MatchSave) -> Result<PathBuf, String> {
        let path = self.dir.join(s.head.file());
        disk::put(&self.dir, &path, &s.to_bytes())?;
        for old in self.list().into_iter().skip(KEEP) {
            self.delete(&old.path);
        }
        Ok(path)
    }

    /// The saves, newest first (files that aren't saves left out).
    pub fn list(&self) -> Vec<Entry> {
        let mut out: Vec<Entry> = disk::names(&self.dir)
            .into_iter()
            .map(|n| self.dir.join(n))
            .filter(|p| p.extension().is_some_and(|x| x == "sav"))
            .filter_map(|path| Some(Entry { head: MatchSave::head_of(&disk::get(&path).ok()?).ok()?, path }))
            .collect();
        out.sort_by(|a, b| b.head.saved.cmp(&a.head.saved).then_with(|| a.path.cmp(&b.path)));
        out
    }

    pub fn read(&self, path: &Path) -> Result<MatchSave, String> {
        MatchSave::from_bytes(&disk::get(path)?)
    }

    pub fn delete(&self, path: &Path) {
        disk::remove(&self.dir, path);
    }
}

/// Where save files live: the file system.
#[cfg(not(target_arch = "wasm32"))]
mod disk {
    use std::path::Path;

    pub fn put(dir: &Path, path: &Path, b: &[u8]) -> Result<(), String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("can't make {}: {e}", dir.display()))?;
        let part = path.with_extension("part");
        std::fs::write(&part, b).and_then(|()| std::fs::rename(&part, path)).map_err(|e| format!("can't write {}: {e}", path.display()))
    }

    pub fn get(path: &Path) -> Result<Vec<u8>, String> {
        std::fs::read(path).map_err(|e| format!("can't read {}: {e}", path.display()))
    }

    pub fn names(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).collect()
    }

    pub fn remove(_dir: &Path, path: &Path) {
        let _ = std::fs::remove_file(path);
    }
}

/// M198: in the browser, the page's storage (`store`: text only): each save as text under its path, and the
/// folder's names in an index beside them.
#[cfg(target_arch = "wasm32")]
mod disk {
    use super::text;
    use std::path::Path;

    fn index(dir: &Path) -> std::path::PathBuf {
        dir.join("index.txt")
    }

    pub fn put(dir: &Path, path: &Path, b: &[u8]) -> Result<(), String> {
        crate::store::write(path, text::encode(b)).map_err(|e| format!("can't keep the save: {e}"))?;
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let mut all = names(dir);
        if !all.contains(&name) {
            all.push(name);
            crate::store::write(index(dir), all.join("\n")).map_err(|e| format!("can't keep the save: {e}"))?;
        }
        Ok(())
    }

    pub fn get(path: &Path) -> Result<Vec<u8>, String> {
        let t = crate::store::read_to_string(path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
        text::decode(&t).ok_or_else(|| format!("{} is damaged", path.display()))
    }

    pub fn names(dir: &Path) -> Vec<String> {
        crate::store::read_to_string(index(dir)).unwrap_or_default().lines().filter(|l| !l.is_empty()).map(str::to_string).collect()
    }

    /// The page's storage can't drop a key through `store`: emptied (so it takes no room) and out of the index.
    pub fn remove(dir: &Path, path: &Path) {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let _ = crate::store::write(path, "");
        let all: Vec<String> = names(dir).into_iter().filter(|n| *n != name).collect();
        let _ = crate::store::write(index(dir), all.join("\n"));
    }
}

/// Bytes as storage-safe text (base64, standard alphabet, padded), for the browser's saves.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod text {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    pub fn encode(b: &[u8]) -> String {
        let mut out = String::with_capacity(b.len().div_ceil(3) * 4);
        for c in b.chunks(3) {
            let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
            for k in 0..4 {
                out.push(if k <= c.len() { ABC[(n >> (18 - 6 * k) & 63) as usize] as char } else { '=' });
            }
        }
        out
    }

    pub fn decode(t: &str) -> Option<Vec<u8>> {
        let t = t.trim_end_matches('=').as_bytes();
        let mut out = Vec::with_capacity(t.len() * 3 / 4);
        for c in t.chunks(4) {
            if c.len() == 1 {
                return None;
            }
            let mut n = 0u32;
            for (k, x) in c.iter().enumerate() {
                n |= (ABC.iter().position(|a| a == x)? as u32) << (18 - 6 * k);
            }
            out.extend_from_slice(&n.to_be_bytes()[1..c.len()]);
        }
        Some(out)
    }
}

/// B1069: a save being written off the main thread (the pause menu's Save and Quit), so the screen keeps drawing.
pub struct Writing {
    job: Option<crate::jobs::Job<Result<PathBuf, String>>>,
    /// Written at once: no async pool (headless tests).
    done: Option<Result<PathBuf, String>>,
}

impl Writing {
    /// Starts writing `save` into `saves`; the time it took is logged. `HST_SAVE_DELAY=<secs>` holds it that long first
    /// (a slow phone's storage, for checking the indicator over the wait).
    pub fn start(saves: Saves, save: MatchSave) -> Self {
        let write = Self::write(saves, save);
        if bevy::tasks::AsyncComputeTaskPool::try_get().is_none() {
            return Writing { job: None, done: Some(write()) };
        }
        Writing { job: crate::jobs::spawn(write), done: None }
    }

    /// The write itself, timed (and held by `HST_SAVE_DELAY`).
    fn write(saves: Saves, save: MatchSave) -> impl FnOnce() -> Result<PathBuf, String> + Send + 'static {
        move || {
            let at = std::time::Instant::now();
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(s) = std::env::var("HST_SAVE_DELAY").ok().and_then(|s| s.parse::<f32>().ok()) {
                std::thread::sleep(std::time::Duration::from_secs_f32(s.max(0.0)));
            }
            let r = saves.write(&save);
            info!("save and quit: save written in {:.1} ms ({})", at.elapsed().as_secs_f64() * 1000.0, if r.is_ok() { "ok" } else { "failed" });
            r
        }
    }

    /// The write's result, once it's done (once).
    pub fn poll(&mut self) -> Option<Result<PathBuf, String>> {
        if let Some(r) = self.done.take() {
            return Some(r);
        }
        self.job.as_mut()?.poll().inspect(|_| self.job = None)
    }
}

#[cfg(test)]
mod tests {
    /// B1069: Save and Quit's write lands the save, at once with no pool and off the main thread with one. T155: the
    /// async pool is global to the test process (another test may have started it), so the at-once half is built
    /// without asking for it, and the pooled half waits for its job instead of timing it.
    #[test]
    fn save_and_quit_writes_off_thread() {
        let dir = scratch("writing");
        let mut w = Writing { job: None, done: Some(Writing::write(Saves::new(&dir), MatchSave { head: head(vec![3, 1], 7), state: vec![1, 2, 3] })()) };
        let path = w.poll().expect("done").expect("written");
        assert!(w.poll().is_none(), "once");
        assert_eq!(Saves::new(&dir).read(&path).unwrap().state, vec![1, 2, 3]);
        bevy::tasks::AsyncComputeTaskPool::get_or_init(bevy::tasks::TaskPool::new);
        let mut w = Writing::start(Saves::new(&dir), MatchSave { head: head(vec![4, 1], 8), state: vec![4] });
        assert!(w.done.is_none(), "handed to the pool");
        let r = w.job.take().expect("a job").wait();
        assert!(w.poll().is_none(), "taken");
        assert_eq!(Saves::new(&dir).read(&r.unwrap()).unwrap().state, vec![4]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    use super::super::*;
    use super::*;
    use crate::{Args, GameSpace};

    fn head(chars: Vec<usize>, saved: u64) -> Head {
        let setup = Setup { singles: true, chars, outfits: vec![0, 0], humans: [true, false, false, false], sets: 1, games: 4, hz: 60, ..default() };
        Head { build: "1.7.4 abc".into(), mode: Mode::Local, saved, setup, summary: Summary::default() }
    }

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("hst-save-game-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn a_line_up_keeps_one_save_and_the_newest_five_stay() {
        let dir = scratch("keep");
        let saves = Saves::new(&dir);
        for (i, c) in (0..7).enumerate() {
            saves.write(&MatchSave { head: head(vec![c, 1], 100 + i as u64), state: vec![i as u8; 3] }).unwrap();
        }
        // the same line-up again replaces its save
        saves.write(&MatchSave { head: head(vec![6, 1], 200), state: vec![9] }).unwrap();
        let list = saves.list();
        assert_eq!(list.len(), KEEP);
        let saved: Vec<_> = list.iter().map(|e| e.head.saved).collect();
        assert_eq!(saved, [200, 105, 104, 103, 102]);
        let s = saves.read(&list[0].path).unwrap();
        assert_eq!((s.head, s.state), (head(vec![6, 1], 200), vec![9]));
        // another mode is another save
        let mut online = head(vec![6, 1], 300);
        online.mode = Mode::Online;
        saves.write(&MatchSave { head: online, state: vec![] }).unwrap();
        assert_eq!(saves.list().iter().filter(|e| e.head.setup.chars == [6, 1]).count(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// M199: an online save's lobby comes back from the file with its players' ids (a lobby never sends them).
    #[test]
    fn an_online_save_keeps_its_lobby() {
        let mut room = crate::net::Room { doubles: true, court: 4, names: [("host".into(), "Ann".into()), ("g".into(), "Gil".into())].into(), ..Default::default() };
        room.ids.insert("g".into(), "id-g".into());
        room.ping.insert("g".into(), 40);
        let mut h = head(vec![6, 1, 2, 3], 1);
        h.mode = Mode::Online;
        h.setup.lobby = Some(Lobby::of(&room));
        let back = MatchSave::from_bytes(&MatchSave { head: h, state: vec![7] }.to_bytes()).unwrap();
        let r = back.head.setup.lobby.unwrap().room();
        assert_eq!((r.court, r.doubles, r.names, r.ids.get("g").map(String::as_str)), (4, true, room.names, Some("id-g")));
        assert!(r.ping.is_empty() && r.resume.is_none());
        // a save from before M199 reads with none
        let old = serde_json::to_string(&head(vec![6, 1], 1)).unwrap().replace(",\"lobby\":null", "");
        assert!(serde_json::from_str::<Head>(&old).unwrap().setup.lobby.is_none());
    }

    /// M198: the browser's saves as text come back byte for byte, every tail length.
    #[test]
    fn save_text_round_trips() {
        assert_eq!(text::encode(b"Man"), "TWFu");
        assert_eq!(text::encode(b"Ma"), "TWE=");
        assert_eq!(text::encode(b"M"), "TQ==");
        for n in 0..300 {
            let b: Vec<u8> = (0..n).map(|i| (i * 37 + n) as u8).collect();
            assert_eq!(text::decode(&text::encode(&b)).as_deref(), Some(&b[..]), "{n} bytes");
        }
        assert_eq!(text::decode("T"), None);
        assert_eq!(text::decode("T!=="), None);
    }

    #[test]
    fn refusals_say_why() {
        // B805: saved in another build (this one's isn't 1.7.4), it's still offered
        let h = head(vec![6, 1], 0);
        assert_ne!(h.build, crate::handshake::build());
        assert_eq!(h.check_in(0, 60), Ok(()));
        assert_eq!(h.check_in(1, 60), Err(Refusal::Rules));
        assert_eq!(h.check_in(0, 50), Err(Refusal::Rules));
        // a mod at another version, then gone
        let dir = scratch("mods");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mod.json"), r#"{"version":"2"}"#).unwrap();
        let mut h = h;
        h.setup.mods = vec![None, Some(ModPin::of(&dir))];
        assert_eq!(h.check_in(0, 60), Ok(()));
        std::fs::write(dir.join("mod.json"), r#"{"version":"3"}"#).unwrap();
        assert_eq!(h.check_in(0, 60).unwrap_err().to_string(), "Mods changed");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(h.check_in(0, 60), Err(Refusal::Mods));
        // not a save, or one cut short
        assert!(MatchSave::from_bytes(b"hello").is_err());
        let b = MatchSave { head: head(vec![6, 1], 0), state: vec![1, 2] }.to_bytes();
        assert!(MatchSave::from_bytes(&b[..20]).is_err());
    }

    /// A headless match set up from `setup` (the match's own modules, no window or sound).
    fn app(s: &Setup) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.init_asset::<crate::gs::GsMaterial>();
        let base = Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 1, pads: None };
        s.insert(app.world_mut(), &base).unwrap();
        // another test may have turned autoplay on for the whole run: the recording's pads play 1P
        app.world_mut().resource_mut::<Pads>().autoplay = false;
        app.init_resource::<tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_plugins((cutaway::plugin, bodyhit::plugin, surprise::plugin, reaction_voices::plugin, match_stats::plugin, panel::plugin, popups::plugin, npcs::plugin, foot_fx::plugin, weather::plugin, heard::plugin));
        app.add_systems(PostStartup, super::super::setup);
        app.add_systems(FixedUpdate, (remember, effects::tick, tick_input::systems(), control, simulate, start_effects, age_balloons, motions, character::tick, played_out, held_ball).chain().before(instant_replay::run));
        app.add_plugins((instant_replay::plugin, super::plugin));
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);
        app.world_mut().run_schedule(PostStartup);
        app
    }

    fn tick(app: &mut App, pad: [hst_sim::replay::Pad; 4]) -> u64 {
        app.insert_resource(tick_input::Replay([pad].into()));
        app.world_mut().run_schedule(FixedUpdate);
        snapshot::state_hash(app.world_mut())
    }

    /// The point's start kept now (its `Arc`'s address tells a new one).
    fn kept(app: &App) -> usize {
        app.world().resource::<PointStart>().0.as_ref().map_or(0, |s| Arc::as_ptr(s) as usize)
    }

    /// A match saved mid-point, through the file, into a fresh match: from the point's start, the same pads give the
    /// same state every tick as the match that went on.
    #[test]
    fn save_game() {
        let (Ok(rec), true) = (hst_data::fixture::read("fixtures/round1.bin"), hst_data::fixture::has_iso()) else {
            return;
        };
        // T123: a heavy turn (its peak alone, MB) before the match
        crate::play::heavy_tests::take(600);
        let pads: Vec<_> = hst_sim::replay::frames(&rec).iter().map(|f| [tick_input::recorded(f.pad(0)), tick_input::IDLE, tick_input::IDLE, tick_input::IDLE]).collect();
        let setup = Setup { singles: true, chars: vec![6, 1], outfits: vec![], humans: [true, false, false, false], court: 0, umpire: 4, sets: 1, games: 4, hz: 60, ..default() };
        let mut a = app(&setup);
        // the hashes after each tick, and the tick each point's start was kept after
        let (mut hashes, mut starts) = (vec![], vec![]);
        let mut last = kept(&a);
        for p in &pads {
            hashes.push(tick(&mut a, *p));
            if kept(&a) != last {
                last = kept(&a);
                starts.push(hashes.len() - 1);
            }
            // a later point, well into it
            if starts.len() >= 2 && hashes.len() > starts[starts.len() - 1] + 200 {
                break;
            }
        }
        let at = *starts.last().unwrap();
        assert!(at > 0 && hashes.len() > at + 200, "the recording reached a later point well in ({starts:?})");
        let save = capture(a.world_mut(), Mode::Local, vec![]).unwrap();
        assert_eq!(save.head.setup.chars, setup.chars);
        assert_eq!(save.head.setup.humans, setup.humans);
        // saving changed nothing in the match
        let n = 2400;
        let now = snapshot::state_hash(a.world_mut());
        assert_eq!(now, *hashes.last().unwrap());
        let mut on: Vec<u64> = hashes[at..].to_vec();
        while on.len() < n + 1 {
            let p = pads[at + on.len()];
            on.push(tick(&mut a, p));
        }

        // B805: stamped by an older release, it still resumes
        let mut save = save;
        save.head.build = "1.11.0-beta.1 0000000".into();
        let dir = scratch("resume");
        let saves = Saves::new(&dir);
        let path = saves.write(&save).unwrap();
        let back = saves.read(&path).unwrap();
        assert_eq!(back.head.check_in(crate::rules_choice::chosen(), 60), Ok(()));
        let mut b = app(&back.head.setup);
        resume(b.world_mut(), &back).unwrap();
        assert_eq!(snapshot::state_hash(b.world_mut()), on[0], "the save's state is the point's start");
        let again: Vec<u64> = (1..=n).map(|k| tick(&mut b, pads[at + k])).collect();
        for (k, (x, y)) in on[1..].iter().zip(&again).enumerate() {
            assert_eq!(x, y, "tick {k} after the point's start differs");
        }
        assert!(again.windows(2).any(|w| w[0] != w[1]), "the state never changed");
        // B805: a state that stops reading part way (the match read, a later part not: another build's layout) leaves
        // the fresh match as it was set up; one cut short too
        let mut c = app(&back.head.setup);
        let fresh = snapshot::state_hash(c.world_mut());
        let (now, serve): (Vec<u8>, Option<Vec<u8>>) = bincode::deserialize(&back.state).unwrap();
        let mut parts: Vec<Option<Vec<u8>>> = bincode::deserialize(&now).unwrap();
        assert!(parts.len() > 4, "the match's parts and the modules'");
        for p in &mut parts[4..] {
            *p = Some(vec![0xff; 3]);
        }
        let damaged = bincode::serialize(&(bincode::serialize(&parts).unwrap(), serve)).unwrap();
        for state in [damaged, back.state[..back.state.len() / 2].to_vec()] {
            assert!(resume(c.world_mut(), &MatchSave { head: back.head.clone(), state }).is_err());
            assert_eq!(snapshot::state_hash(c.world_mut()), fresh, "a failed resume left the match as it was set up");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
