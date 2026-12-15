//! T35 Bug recording: from launch, the session's seed, settings, installed mods with their versions, the data folder's
//! small files and every frame's keys, typed text and controller input go to `bugrec/` in the data folder (the last
//! [`KEEP`] sessions), so a player's bug can be played again on a developer's machine (`HST_REPLAY=FILE`).
//!
//! What would make a replay go its own way is pinned by the recording:
//! - the menus' dice (Random picks, Gauntlet runs, tournament draws, first server, the loading hint, the ceremony's
//!   lines) draw from [`dice`], a generator on the session's seed, instead of a fresh random key each time;
//! - the menus' clock ([`unix_micros`], [`instant`], [`local_hour`]: the Clubhouse sky, the Daily challenge's day, the
//!   tournament countdown, save times) is the session's start time plus the time the frames took, counted only while no
//!   loading screen is up;
//! - each frame's length is recorded and fed back as the frame's time step, so the menus' and the match's 60 Hz ticks
//!   land on the same frames.
//!
//! A loading screen takes as long as the machine needs, so a replay keys each frame to the loading screens around it:
//! the frames after the n-th loading screen line up with the recording's frames after its n-th, and frames recorded
//! under a loading screen that the replay has already left are skipped (their controller events still go in).
//!
//! Not recorded: the mouse and touches, and window focus. A replay plays on this machine's own disc and mods (the
//! recording names the mods and versions it had; a difference is logged).
//!
//! B890: each match's setup (its flags, its mods' ids and versions, its seed) goes in the recording too, so
//! `HST_REPLAY=FILE --match N` starts the N-th match straight away and plays only its frames, its mods found at the
//! recorded versions or fetched from the mod store ([`match_start`]).

use bevy::input::ButtonInput;
use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, RawGamepadEvent};
use bevy::input::keyboard::{KeyCode, KeyboardInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

pub mod file;
pub mod match_start;
pub mod report;
mod replay;
#[cfg(test)]
mod tests;

pub use file::{Frame, Header, PadEvent, Typed};

/// How many sessions' recordings stay in `bugrec/` (the oldest goes when a new one starts).
pub const KEEP: usize = 5;

/// The folder in the data folder the recordings go in.
pub const DIR: &str = "bugrec";

/// The session: its seed and start time, from the clock at launch or from the recording a replay plays.
struct Session {
    seed: u64,
    unix_micros: i64,
    utc_offset: i32,
    start: web_time::Instant,
}

static SESSION: OnceLock<Session> = OnceLock::new();
/// Dice drawn so far this session.
static DRAWS: AtomicU64 = AtomicU64::new(0);
/// Frame time counted into the session clock so far (nanoseconds; only frames with no loading screen up).
static LIVE: AtomicU64 = AtomicU64::new(0);
/// A loading screen was up at the end of the last frame (set by the app: `set_covered`).
static COVERED: AtomicBool = AtomicBool::new(false);

/// Starts the session (once; later calls keep the first): `seed` and the clock at `unix_micros`, `utc_offset` seconds
/// east of UTC.
fn open(seed: u64, unix_micros: i64, utc_offset: i32) {
    let _ = SESSION.set(Session { seed, unix_micros, utc_offset, start: web_time::Instant::now() });
}

/// Whether a session runs (the game's start-up: [`begin`] or a replay). Without one (tests, tools) the dice are fresh
/// random keys and the clock is the real one, as before.
pub fn active() -> bool {
    SESSION.get().is_some()
}

/// The session's seed (0 without a session).
pub fn seed() -> u64 {
    SESSION.get().map_or(0, |s| s.seed)
}

/// splitmix64: one well-mixed word from `x`.
pub(crate) fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// The front end's dice: the session's next draw (never the match's RNG). Without a session, std's per-call hasher
/// keys, as the menus drew before.
pub fn dice() -> u64 {
    match SESSION.get() {
        Some(s) => mix(s.seed ^ mix(DRAWS.fetch_add(1, Relaxed))),
        None => std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), DRAWS.fetch_add(1, Relaxed)),
    }
}

/// The session clock: microseconds since 1970.
pub fn unix_micros() -> i64 {
    match SESSION.get() {
        Some(s) => s.unix_micros + (LIVE.load(Relaxed) / 1000) as i64,
        None => web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_micros() as i64),
    }
}

/// The session clock as an `Instant` (countdowns and reveals in the menus).
pub fn instant() -> web_time::Instant {
    match SESSION.get() {
        Some(s) => s.start + std::time::Duration::from_nanos(LIVE.load(Relaxed)),
        None => web_time::Instant::now(),
    }
}

/// The session clock's local time of day in hours (the zone the recording was made in), or `None` without a session.
pub fn local_hour() -> Option<f32> {
    let s = SESSION.get()?;
    let secs = unix_micros().div_euclid(1_000_000) + i64::from(s.utc_offset);
    let day = secs.rem_euclid(86_400);
    Some((day / 3600) as f32 + (day % 3600 / 60) as f32 / 60.0)
}

/// The app's word on its loading screen at the end of each frame (`mode::covered`).
pub fn set_covered(on: bool) {
    COVERED.store(on, Relaxed);
}

/// A loading screen was up as this frame started.
pub fn covered() -> bool {
    COVERED.load(Relaxed)
}

/// What [`begin`] needs from the game: its build, the local zone and the data folder.
pub struct Start<'a> {
    pub build: &'a str,
    /// Seconds east of UTC.
    pub utc_offset: i32,
    pub args: &'a [String],
    pub data: std::path::PathBuf,
}

/// The recording under way.
struct Recorder {
    path: std::path::PathBuf,
    /// Frame lines not written yet.
    lines: String,
    frames: usize,
}

static RECORDER: Mutex<Option<Recorder>> = Mutex::new(None);
/// The data folder [`begin`] was given (a bug report's recordings and settings come from it).
static DATA: OnceLock<std::path::PathBuf> = OnceLock::new();

/// Frames held before a chunk goes to the file (~5 s at 60 fps; a crash loses at most these).
const CHUNK: usize = 300;

/// Desktop and phone start-up, after the data folder is known: the session starts on the clock (a replay has started it
/// already, from its recording, and records nothing) and the recording file is opened, the oldest past [`KEEP`]
/// removed. `HST_NO_BUGREC=1` records nothing.
pub fn begin(s: Start) {
    let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap_or_default();
    let fresh = !active();
    let _ = DATA.set(s.data.clone());
    open(mix(now.as_nanos() as u64 ^ u64::from(std::process::id())), now.as_micros() as i64, s.utc_offset);
    if !fresh || replay::on() || std::env::var_os("HST_NO_BUGREC").is_some() {
        return;
    }
    let dir = s.data.join(DIR);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return warn!("bug recording: can't make {}: {e}", dir.display());
    }
    file::keep_newest(&dir, KEEP - 1);
    let session = SESSION.get().expect("opened above");
    let header = Header {
        format: file::FORMAT,
        build: s.build.into(),
        os: std::env::consts::OS.into(),
        seed: session.seed,
        unix_micros: session.unix_micros,
        utc_offset: session.utc_offset,
        args: s.args.to_vec(),
        settings: std::fs::read_to_string(s.data.join("settings.txt")).unwrap_or_default(),
        mods: file::mods(&s.data.join("mods")),
        files: file::snapshot(&s.data),
    };
    let path = dir.join(format!("{}-{}.{}", now.as_secs(), std::process::id(), file::EXT));
    if let Err(e) = file::create(&path, &header) {
        return warn!("bug recording: {}: {e}", path.display());
    }
    *RECORDER.lock().unwrap() = Some(Recorder { path, lines: String::new(), frames: 0 });
    // a crash's last frames too
    let was = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        flush();
        was(info);
    }));
}

/// The recording's frames held so far, written out.
pub fn flush() {
    let Ok(mut r) = RECORDER.try_lock() else { return };
    let Some(r) = r.as_mut() else { return };
    if r.lines.is_empty() {
        return;
    }
    if let Err(e) = file::append(&r.path, &r.lines) {
        warn!("bug recording: {}: {e}", r.path.display());
    }
    r.lines.clear();
}

/// Settings → Save Bug Report: a report from this session's data folder (see [`report`]); where it went.
pub fn save_report(build: &str) -> Result<std::path::PathBuf, String> {
    report::save(DATA.get().ok_or("no data folder")?, build)
}

/// F146: Settings → Share Log: this session's log folder and its log files ([`report::log_files`]).
pub fn log_files() -> Result<(std::path::PathBuf, Vec<std::path::PathBuf>), String> {
    Ok(report::log_files(DATA.get().ok_or("no data folder")?))
}

/// This session's recording, if one is being made.
pub fn current() -> Option<std::path::PathBuf> {
    RECORDER.lock().unwrap().as_ref().map(|r| r.path.clone())
}

fn push(f: &Frame) {
    let mut g = RECORDER.lock().unwrap();
    let Some(r) = g.as_mut() else { return };
    r.lines.push_str(&file::line(f));
    r.lines.push('\n');
    r.frames += 1;
    if r.frames.is_multiple_of(CHUNK) {
        drop(g);
        flush();
    }
}

/// Where in `PreUpdate` the keys are taken (recording) or put back (replay): after the input systems and the scripted
/// keys (`HST_KEYS`), before the loading screen's hush, which then drops the same presses in both.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Keys;

/// Where in `Last` the game sets [`set_covered`] (`HST_REC_SHOTS`' frames go before, as the frame's `c` does).
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Covered;

/// The app's part: the session clock, the recording or the replay, and `HST_REC_SHOTS`'s frames.
pub fn plugin(app: &mut App) {
    app.add_systems(First, advance_clock.after(bevy::time::TimeSystems));
    app.configure_sets(PreUpdate, Keys.after(bevy::input::InputSystems));
    if replay::on() {
        replay::plugin(app);
    } else if RECORDER.lock().unwrap().is_some() {
        app.add_systems(PreUpdate, capture.in_set(Keys)).add_systems(Last, flush_on_exit);
    }
    if std::env::var_os("HST_REC_SHOTS").is_some() {
        app.add_systems(Last, shots.before(Covered));
    }
}

/// The session clock goes on by this frame's time, unless a loading screen was up.
fn advance_clock(time: Res<Time<Real>>) {
    if !covered() {
        LIVE.fetch_add(time.delta().as_nanos() as u64, Relaxed);
    }
}

/// Which recorded pad (0, 1, …, in the order they connected) each live gamepad entity is.
#[derive(Default)]
struct PadIds(Vec<Entity>);

impl PadIds {
    fn of(&mut self, e: Entity) -> u8 {
        self.0.iter().position(|&x| x == e).unwrap_or_else(|| {
            self.0.push(e);
            self.0.len() - 1
        }) as u8
    }
}

/// This frame into the recording: its length, the loading screen, the keys held and changed, the text typed, the
/// controllers' events and a window size change.
#[allow(clippy::too_many_arguments)]
fn capture(
    time: Res<Time<Real>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut typed: MessageReader<KeyboardInput>,
    mut raw: MessageReader<RawGamepadEvent>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut ids: Local<PadIds>,
    mut held: Local<Vec<KeyCode>>,
    mut size: Local<Option<[f32; 3]>>,
    fixed: Res<Time<Fixed>>,
    mut was_covered: Local<bool>,
) {
    let mut f = Frame { d: time.delta().as_nanos() as u64, c: covered(), ..default() };
    // B890: a match started since the last frame, or its setup took its seed
    {
        let mut pending = PENDING_MATCH.lock().unwrap();
        f.m = pending.0.take().map(Box::new);
        f.ms = pending.1.take();
    }
    // out from under a loading screen: the fixed clock's part-tick then (each run's loading leaves its own)
    if std::mem::replace(&mut *was_covered, f.c) && !f.c {
        f.o = Some(fixed.overstep().as_nanos() as u64);
    }
    if let Some(keys) = keys {
        let mut now: Vec<KeyCode> = keys.get_pressed().copied().collect();
        file::sort_keys(&mut now);
        if now != *held {
            f.k = Some(now.clone());
            *held = now;
        }
        f.jp = keys.get_just_pressed().copied().collect();
        f.jr = keys.get_just_released().copied().collect();
        file::sort_keys(&mut f.jp);
        file::sort_keys(&mut f.jr);
    }
    f.t = typed.read().map(Typed::from).collect();
    for e in raw.read() {
        f.p.push(match e {
            RawGamepadEvent::Connection(c) => match &c.connection {
                GamepadConnection::Connected { name, vendor_id, product_id } => PadEvent::On { pad: ids.of(c.gamepad), name: name.clone(), vendor: *vendor_id, product: *product_id, exact: false },
                GamepadConnection::Disconnected => PadEvent::Off { pad: ids.of(c.gamepad) },
            },
            RawGamepadEvent::Button(b) => PadEvent::B { pad: ids.of(b.gamepad), b: b.button, v: b.value },
            RawGamepadEvent::Axis(a) => PadEvent::A { pad: ids.of(a.gamepad), a: a.axis, v: a.value },
        });
    }
    for (gamepad, mut e) in std::mem::take(&mut *NOTED.lock().unwrap()) {
        let id = ids.of(gamepad);
        match &mut e {
            PadEvent::On { pad, .. } | PadEvent::Off { pad } | PadEvent::B { pad, .. } | PadEvent::A { pad, .. } => *pad = id,
        }
        f.p.push(e);
    }
    if let Ok(w) = window.single() {
        let now = [w.resolution.physical_width() as f32, w.resolution.physical_height() as f32, w.resolution.scale_factor()];
        if *size != Some(now) {
            f.w = Some(now);
            *size = Some(now);
        }
    }
    push(&f);
}

fn flush_on_exit(mut exit: MessageReader<AppExit>) {
    if exit.read().next().is_some() {
        flush();
    }
}

/// `HST_REC_SHOTS=DIR` (`HST_REC_EVERY=N`, default 30): every N-th frame after each loading screen saved as
/// `DIR/eEE_fFFFFFF.png` (E the loading screens so far, F the frame since the last), in a recording and its replay
/// alike, so the two runs' pictures pair up by name.
fn shots(mut commands: Commands, mut at: Local<(u32, u64, bool)>) {
    let (epoch, frame, was) = &mut *at;
    let dir = std::env::var("HST_REC_SHOTS").unwrap_or_default();
    let every = std::env::var("HST_REC_EVERY").ok().and_then(|n| n.parse().ok()).unwrap_or(30u64).max(1);
    if covered() {
        *was = true;
        return;
    }
    if std::mem::take(was) {
        *epoch += 1;
        *frame = 0;
    }
    if frame.is_multiple_of(every) {
        let path = std::path::Path::new(&dir).join(format!("e{epoch:02}_f{frame:06}.png"));
        commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(path));
    }
    *frame += 1;
}

/// B1136: what the pads that set their own state did this frame (`pad` numbers filled in by `capture`).
static NOTED: Mutex<Vec<(Entity, PadEvent)>> = Mutex::new(Vec::new());

/// B1136: a pad with no backend behind it (the phone's on-screen pad), which sets its `Gamepad` itself and so sends no
/// raw events, tells the recording what it did: its connection (`On` with `exact`), `Off`, and each button's or
/// stick's new value (`pad` in `e` is ignored). Called before [`Keys`] in the frame it happened.
pub fn note_pad(gamepad: Entity, e: PadEvent) {
    if RECORDER.lock().unwrap().is_some() {
        NOTED.lock().unwrap().push((gamepad, e));
    }
}

/// B1136: an `exact` pad's recorded button or stick value set straight into its state, as the on-screen pad sets it.
pub(crate) fn set_pad(g: &mut bevy::input::gamepad::Gamepad, e: &PadEvent) {
    use bevy::input::gamepad::GamepadInput;
    match *e {
        PadEvent::B { b, v, .. } => {
            if v > 0.5 {
                g.digital_mut().press(b);
            } else {
                g.digital_mut().release(b);
            }
            g.analog_mut().set(GamepadInput::Button(b), v);
        }
        PadEvent::A { a, v, .. } => {
            g.analog_mut().set(GamepadInput::Axis(a), v);
        }
        PadEvent::On { .. } | PadEvent::Off { .. } => {}
    }
}

/// Writes a recorded pad's connection or input as the pad backends do (`sdl_pad`).
pub(crate) fn write_pad(world: &mut World, gamepad: Entity, e: &PadEvent) {
    use bevy::input::gamepad::{RawGamepadAxisChangedEvent as A, RawGamepadButtonChangedEvent as B};
    let connection = |world: &mut World, c: GamepadConnectionEvent| {
        world.write_message(RawGamepadEvent::from(c.clone()));
        world.write_message(c);
    };
    match e {
        PadEvent::On { name, vendor, product, .. } => connection(world, GamepadConnectionEvent::new(gamepad, GamepadConnection::Connected { name: name.clone(), vendor_id: *vendor, product_id: *product })),
        PadEvent::Off { .. } => connection(world, GamepadConnectionEvent::new(gamepad, GamepadConnection::Disconnected)),
        PadEvent::B { b, v, .. } => {
            world.write_message(RawGamepadEvent::from(B::new(gamepad, *b, *v)));
            world.write_message(B::new(gamepad, *b, *v));
        }
        PadEvent::A { a, v, .. } => {
            world.write_message(RawGamepadEvent::from(A::new(gamepad, *a, *v)));
            world.write_message(A::new(gamepad, *a, *v));
        }
    }
}

/// B890: what the next recorded frame tells of a match: its start, its seed.
static PENDING_MATCH: Mutex<(Option<match_start::MatchStart>, Option<match_start::MatchSeed>)> = Mutex::new((None, None));

/// B890: the menus start a match with `flags` (as on the command line, without the disc): its setup goes in the
/// recording.
pub fn match_started(flags: &[String]) {
    if RECORDER.lock().unwrap().is_none() {
        return;
    }
    let mods = DATA.get().map(|d| d.join("mods")).unwrap_or_default();
    PENDING_MATCH.lock().unwrap().0 = Some(match_start::MatchStart::of(flags, &mods, DRAWS.load(Relaxed), LIVE.load(Relaxed)));
}

/// B890: the match's setup took `seed`: it goes in the recording.
pub fn note_seed(seed: &hst_sim::rng::Seed) {
    if RECORDER.lock().unwrap().is_some() {
        PENDING_MATCH.lock().unwrap().1 = Some(seed.into());
    }
}

/// B890: a replay of one match (`--match N`): its recorded seed, which its setup takes instead of drawing one.
pub fn replay_seed() -> Option<hst_sim::rng::Seed> {
    replay::match_seed()
}

/// B890: a replay of one match (`--match N`): the flags to start it with, mods pointed at this machine's copies (once:
/// the app starts that match instead of the menus).
pub fn replay_match() -> Option<Vec<String>> {
    replay::take_match()
}

/// Desktop start-up, before the data folder is set: `HST_REPLAY=FILE[#N]` (a recording, or a bug report and its N-th
/// recording, newest first, default 0) plays that session again. Its data folder's files go in a scratch folder the
/// replay runs in (`HST_DATA`), the mods and other folders linked from this machine's, and the session starts from
/// the recording's seed and clock. B890: `--match N` (taken out of `argv`) plays only the recording's N-th match (from
/// 1), started directly ([`replay_match`]). Returns whether a replay is set up.
pub fn replay_setup(argv: &mut Vec<String>) -> bool {
    replay::setup(argv)
}

/// A replay runs (`HST_REPLAY`): no pad backend starts and nothing is recorded.
pub fn replaying() -> bool {
    replay::on()
}

/// The replay has played its last recorded frame (the app then quits).
pub fn replay_done() -> bool {
    replay::done()
}
