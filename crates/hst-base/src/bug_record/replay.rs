//! `HST_REPLAY`: a bug recording played again (see the parent module for how the frames line up).

use super::file::{self, Frame, Header};
use bevy::input::ButtonInput;
use bevy::input::gamepad::{Gamepad, GamepadButton, GamepadSettings};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::collections::VecDeque;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ON: AtomicBool = AtomicBool::new(false);
static DONE: AtomicBool = AtomicBool::new(false);
static LOADED: Mutex<Option<(Header, Vec<Frame>)>> = Mutex::new(None);
/// B890: `--match N`: the match's flags (until the app takes them) and its seed.
static MATCH_FLAGS: Mutex<Option<Vec<String>>> = Mutex::new(None);
static MATCH_SEED: Mutex<Option<hst_sim::rng::Seed>> = Mutex::new(None);

pub(super) fn match_seed() -> Option<hst_sim::rng::Seed> {
    // (once: the match the replay starts)
    MATCH_SEED.lock().unwrap().take()
}

pub(super) fn take_match() -> Option<Vec<String>> {
    MATCH_FLAGS.lock().unwrap().take()
}

/// `--match N` taken out of `argv`: N.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn match_arg(argv: &mut Vec<String>) -> Option<String> {
    let i = argv.iter().position(|a| a == "--match")?;
    argv.remove(i);
    (i < argv.len()).then(|| argv.remove(i))
}

pub(super) fn on() -> bool {
    ON.load(Relaxed)
}

/// The replay has played its last frame.
pub fn done() -> bool {
    DONE.load(Relaxed)
}

/// `FILE#N` → the file and N.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn split(spec: &str) -> (&str, usize) {
    match spec.rsplit_once('#') {
        Some((f, n)) if n.parse::<usize>().is_ok() => (f, n.parse().unwrap()),
        _ => (spec, 0),
    }
}

/// A recording, or a bug report's `n`-th newest one.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(super) fn load(path: &Path, n: usize) -> Result<(Header, Vec<Frame>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if super::report::is_report(&bytes) {
        let mut recs = super::report::recordings(&bytes)?;
        recs.reverse();
        let (name, b) = recs.into_iter().nth(n).ok_or(format!("the report has no recording #{n}"))?;
        info!("replay: {name} from the report");
        return file::parse(&b);
    }
    file::parse(&bytes)
}

/// (desktops only: the browser and phones have no environment to set it in)
#[cfg(target_arch = "wasm32")]
pub(super) fn setup(_argv: &mut Vec<String>) -> bool {
    false
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn setup(argv: &mut Vec<String>) -> bool {
    let Some(spec) = std::env::var("HST_REPLAY").ok().filter(|s| !s.is_empty()) else { return false };
    let one_match = match_arg(argv);
    let (path, n) = split(&spec);
    let (header, mut frames) = match load(Path::new(path), n) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("HST_REPLAY: {e}");
            std::process::exit(2);
        }
    };
    let real: std::path::PathBuf = std::env::var_os("HST_DATA").filter(|d| !d.is_empty()).map_or_else(crate::disc::data_dir, Into::into);
    // (the links into it must hold from the scratch folder)
    let real = std::fs::canonicalize(&real).unwrap_or(real);
    let scratch = std::env::temp_dir().join(format!("hst-replay-{}", std::process::id()));
    if let Err(e) = fill(&scratch, &real, &header) {
        eprintln!("HST_REPLAY: {}: {e}", scratch.display());
        std::process::exit(2);
    }
    eprintln!("HST_REPLAY: {} frames of build {} ({}), data folder {}", frames.len(), header.build, header.os, scratch.display());
    if header.build != crate::handshake::build() {
        eprintln!("HST_REPLAY: recorded on build {}, this is {}: it may go its own way", header.build, crate::handshake::build());
    }
    // B890: one match: its frames only, its mods found or fetched at their versions (the session's list doesn't matter)
    let mut start = None;
    if let Some(m) = one_match {
        let (s, f) = match one(&frames, &m, &real, &scratch) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("HST_REPLAY: {e}");
                std::process::exit(2);
            }
        };
        frames = f;
        start = Some(s);
    }
    let here = file::mods(&real.join("mods"));
    for m in header.mods.iter().filter(|_| start.is_none()) {
        match here.iter().find(|h| h.dir == m.dir) {
            None => eprintln!("HST_REPLAY: mod {} ({} {}) isn't installed here", m.dir, m.kind, m.version),
            Some(h) if h.version != m.version => eprintln!("HST_REPLAY: mod {} is version {} here, {} in the recording", m.dir, h.version, m.version),
            _ => {}
        }
    }
    // SAFETY: start-up, before any other thread exists (as `dev_env`)
    // (a store fetch for `--match` set it already, and its threads may still be about)
    if std::env::var_os("HST_DATA").as_deref() != Some(scratch.as_os_str()) {
        unsafe { std::env::set_var("HST_DATA", &scratch) };
    }
    super::open(header.seed, header.unix_micros, header.utc_offset);
    if let Some((draws, live)) = start {
        super::DRAWS.store(draws, Relaxed);
        super::LIVE.store(live, Relaxed);
    }
    ON.store(true, Relaxed);
    *LOADED.lock().unwrap() = Some((header, frames));
    true
}

/// B890: the recording's match `n` (from 1): its frames, and its flags and seed set for the app (the front end's dice
/// and clock at its start returned), its mods found under `real`'s or fetched into `scratch`'s.
#[cfg(not(target_arch = "wasm32"))]
fn one(frames: &[Frame], n: &str, real: &Path, scratch: &Path) -> Result<((u64, u64), Vec<Frame>), String> {
    use super::match_start;
    let starts = match_start::starts(frames);
    let at = n.parse::<usize>().ok().filter(|&k| k >= 1).and_then(|k| starts.get(k - 1).copied());
    let Some(at) = at else { return Err(format!("--match {n}: the recording has {} match(es) (from 1)", starts.len())) };
    let (start, seed, cut) = match_start::cut(frames, at).expect("a start");
    let Some(seed) = seed else { return Err(format!("match {n} was cut short before its setup (no seed recorded)")) };
    let store = scratch.join("replay-mods");
    let flags = start.resolve(&real.join("mods"), &mut |m| {
        // (the store's cache file in the replay's data folder, not the working folder or the player's)
        // SAFETY: start-up, before the first fetch's threads (a second fetch finds it set)
        if std::env::var_os("HST_DATA").as_deref() != Some(scratch.as_os_str()) {
            unsafe { std::env::set_var("HST_DATA", scratch) };
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        crate::store::init("");
        match_start::from_store(m, &store)
    })?;
    eprintln!("HST_REPLAY: match {n}: {} frames, {}", cut.len(), flags.join(" "));
    *MATCH_FLAGS.lock().unwrap() = Some(flags);
    *MATCH_SEED.lock().unwrap() = Some((&seed).into());
    Ok(((start.draws, start.live), cut))
}

#[cfg(not(target_arch = "wasm32"))]
/// The scratch data folder: the recording's files, and this machine's other folders (mods, voices, caches) linked in.
fn fill(scratch: &Path, real: &Path, header: &Header) -> std::io::Result<()> {
    let _ = std::fs::remove_dir_all(scratch);
    std::fs::create_dir_all(scratch.join("saves"))?;
    for (name, bytes) in &header.files {
        if name.split('/').any(|p| p == ".." || p.is_empty()) {
            continue;
        }
        std::fs::write(scratch.join(name), bytes)?;
    }
    #[cfg(unix)]
    for e in std::fs::read_dir(real).into_iter().flatten().flatten() {
        let n = e.file_name();
        // (a report saved during the replay stays in the scratch folder, not among the player's own)
        let keep = n != "saves" && n != super::DIR && n != super::report::DIR && e.file_type().is_ok_and(|t| t.is_dir() || n == "disc.pack");
        if keep {
            let _ = std::os::unix::fs::symlink(e.path(), scratch.join(&n));
        }
    }
    Ok(())
}

/// The recording being played.
#[derive(Resource)]
struct Replay {
    /// The frames left, each with its loading screen's number (see [`episodes`]).
    frames: VecDeque<(u32, Frame)>,
    /// This run's loading screens so far, and whether one was up last frame.
    episode: u32,
    was_covered: bool,
    /// Frames in a row with no recorded frame to play as.
    waited: u32,
    /// The last recorded frame taken from under a loading screen: its loading screen's number and length.
    last_covered: Option<(u32, u64)>,
    /// The recorded frames this frame plays (skipped ones under a loading screen, then the one it plays as).
    pending: Vec<Frame>,
    /// How many of `pending` are skipped ones.
    skipped: usize,
    /// The pad buttons the skipped frames pressed or let go: the recording's loading screen hushed those, so they go
    /// in as held or not, but as this frame's press or release only if the frame it plays as made one.
    hushed: Vec<(Entity, GamepadButton)>,
    /// The button values the frame it plays as wrote.
    own: Vec<(Entity, GamepadButton, f32)>,
    /// This frame plays a recorded one (its keys go in).
    keys_due: bool,
    held: Vec<KeyCode>,
    pads: Vec<Option<Entity>>,
    /// B1136: the recorded pads that set their own state (`On`'s `exact`), by recorded number.
    exact: Vec<bool>,
    /// B1136: those pads' button and stick values this frame, set straight into their state after the input systems
    /// (whether the frame was a skipped one).
    sets: Vec<(Entity, file::PadEvent, bool)>,
}

pub(super) fn plugin(app: &mut App) {
    let Some((_, frames)) = LOADED.lock().unwrap().take() else { return };
    app.insert_resource(Replay { frames: episodes(frames), episode: 0, was_covered: false, waited: 0, last_covered: None, pending: Vec::new(), skipped: 0, hushed: Vec::new(), own: Vec::new(), keys_due: false, held: Vec::new(), pads: Vec::new(), exact: Vec::new(), sets: Vec::new() });
    crate::seats::drop_real_keys(app);
    app.add_systems(First, step.before(bevy::time::TimeSystems))
        .add_systems(PreUpdate, events.after(crate::seats::DropKeys).before(bevy::input::InputSystems))
        .add_systems(PreUpdate, keys.in_set(super::Keys));
}

/// Each frame with the number of loading screens begun by then (one coming up counts at its first frame), which a
/// replay counts the same way for its own.
fn episodes(frames: Vec<Frame>) -> VecDeque<(u32, Frame)> {
    let (mut n, mut was) = (0, false);
    frames
        .into_iter()
        .map(|f| {
            n += u32::from(f.c && !was);
            was = f.c;
            (n, f)
        })
        .collect()
}

/// Which recorded frames this frame plays (`pending`: the ones it skips, then the one it plays as), from where both runs
/// are: loading takes its own time in each, so the frames are matched by loading screen. A recorded frame from a
/// loading screen ago (the recording reached the next one later) is skipped; one from the next loading screen (it
/// reached it sooner) waits; and under a loading screen frames pair only with recorded ones under the same one, the
/// rest skipped if the replay gets out first, waited for if it stays under longer.
fn step(mut r: ResMut<Replay>, mut strategy: ResMut<bevy::time::TimeUpdateStrategy>) {
    let r = &mut *r;
    r.pending.clear();
    r.keys_due = false;
    let covered = super::covered();
    r.episode += u32::from(covered && !r.was_covered);
    r.was_covered = covered;
    let now = r.episode;
    let take = |r: &mut Replay| {
        if let Some((e, f)) = r.frames.pop_front() {
            if f.c {
                r.last_covered = Some((e, f.d));
            }
            r.pending.push(f);
        }
    };
    while r.frames.front().is_some_and(|&(e, ref f)| e < now || e == now && f.c && !covered) {
        take(r);
    }
    let skipped = r.pending.len();
    if r.frames.front().is_some_and(|&(e, ref f)| e == now && f.c == covered) {
        take(r);
    }
    // nothing to play as (the skipped frames' controller and text events still go in, their keys don't): a 60th of a
    // second's wait, given up after a minute (this run never gets where the recording went)
    r.keys_due = r.pending.len() > skipped;
    r.skipped = skipped;
    r.waited = if r.keys_due || r.frames.is_empty() { 0 } else { r.waited + 1 };
    // B891: under a loading screen, every frame as long as the recording's last one under it
    let d = match cover_end(r, now) {
        Some(d) if covered => d,
        _ if r.keys_due => r.pending.last().expect("taken").d,
        _ => 1_000_000_000 / 60,
    };
    *strategy = bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_nanos(d));
    if r.waited == 3600 {
        warn!("replay: this run went its own way ({} recorded frames left)", r.frames.len());
    }
    if r.frames.is_empty() && !r.keys_due || r.waited >= 3600 {
        DONE.store(true, Relaxed);
    }
}

/// B891: the length of the recording's last frame under loading screen `now`. The game takes its cover down at the start
/// of a frame the recording still counts as under it, and the match intro's clock starts on that frame's time, the
/// only one under a loading screen anything runs on; which frame that is here, this machine's loading decides, so each
/// frame under the loading screen takes it.
fn cover_end(r: &Replay, now: u32) -> Option<u64> {
    let ahead = r.frames.iter().take_while(|&&(e, ref f)| e == now && f.c).last().map(|(_, f)| f.d);
    ahead.or(r.last_covered.filter(|&(e, _)| e == now).map(|(_, d)| d))
}

/// The frames' typed keys, controller events and window size, in before the input systems.
fn events(world: &mut World) {
    let pending = std::mem::take(&mut world.resource_mut::<Replay>().pending);
    let skipped = world.resource::<Replay>().skipped;
    let (mut hushed, mut own, mut sets) = (Vec::new(), Vec::new(), Vec::new());
    let window = world.query_filtered::<Entity, With<PrimaryWindow>>().iter(world).next();
    for (n, f) in pending.iter().enumerate() {
        if let Some(w) = window {
            for t in &f.t {
                world.write_message(t.event(w));
            }
            // a resize the player made, as its logical size (the screen's scale is this machine's; a window coming up at
            // its start size and then the desktop's isn't a resize: it's the same here)
            if let Some([x, y, s]) = f.w
                && let Some(mut win) = world.get_mut::<Window>(w)
                && ((x / s - win.resolution.width()).abs() > 0.5 || (y / s - win.resolution.height()).abs() > 0.5)
            {
                win.resolution.set(x / s, y / s);
            }
        }
        for p in &f.p {
            let i = p.pad() as usize;
            let mut pads = std::mem::take(&mut world.resource_mut::<Replay>().pads);
            if pads.len() <= i {
                pads.resize(i + 1, None);
            }
            let e = *pads[i].get_or_insert_with(|| world.spawn(Name::new("replayed pad")).id());
            world.resource_mut::<Replay>().pads = pads;
            let mut r = world.resource_mut::<Replay>();
            if let file::PadEvent::On { exact, .. } = p {
                if r.exact.len() <= i {
                    r.exact.resize(i + 1, false);
                }
                r.exact[i] = *exact;
            }
            if matches!(p, file::PadEvent::B { .. } | file::PadEvent::A { .. }) && r.exact.get(i).copied().unwrap_or(false) {
                sets.push((e, p.clone(), n < skipped));
                continue;
            }
            super::write_pad(world, e, p);
            if let file::PadEvent::B { b, v, .. } = p {
                if n < skipped {
                    hushed.push((e, *b));
                } else {
                    own.push((e, *b, *v));
                }
            }
        }
    }
    let mut r = world.resource_mut::<Replay>();
    r.pending = pending;
    r.hushed = hushed;
    r.own = own;
    r.sets = sets;
}

/// The keys held, pressed and released as recorded (the scripted-key path's: straight into `ButtonInput`).
/// And the fixed clock's part-tick set as recorded after a loading screen, so the ticks fall on the same frames.
fn keys(mut r: ResMut<Replay>, mut keys: ResMut<ButtonInput<KeyCode>>, mut fixed: ResMut<Time<Fixed>>, mut gamepads: Query<(&mut Gamepad, Option<&GamepadSettings>)>) {
    hush_skipped(&mut r, &mut gamepads);
    set_exact(&mut r, &mut gamepads);
    if !r.keys_due {
        return;
    }
    if let Some(o) = r.pending.last().and_then(|f| f.o) {
        let now = fixed.overstep();
        fixed.discard_overstep(now);
        fixed.accumulate_overstep(std::time::Duration::from_nanos(o));
    }
    let r = &mut *r;
    for f in &r.pending {
        if let Some(k) = &f.k {
            r.held = k.clone();
        }
    }
    let last = r.pending.last().expect("keys_due");
    force(&mut keys, &r.held, &last.jp, &last.jr);
}

/// B1136: the on-screen pad's values as it set them; a skipped frame's press or release goes in as held or not only
/// (the recording's loading screen hushed it), unless the frame it plays as made it.
fn set_exact(r: &mut Replay, gamepads: &mut Query<(&mut Gamepad, Option<&GamepadSettings>)>) {
    for (e, p, skipped) in std::mem::take(&mut r.sets) {
        let Ok((mut g, _)) = gamepads.get_mut(e) else { continue };
        super::set_pad(&mut g, &p);
        if let (true, file::PadEvent::B { b, .. }) = (skipped, &p) {
            g.digital_mut().clear_just_pressed(*b);
            g.digital_mut().clear_just_released(*b);
        }
    }
}

/// The skipped frames' button presses and releases taken back (the recording's loading screen dropped them), but
/// those the frame it plays as made itself.
fn hush_skipped(r: &mut Replay, gamepads: &mut Query<(&mut Gamepad, Option<&GamepadSettings>)>) {
    let own = std::mem::take(&mut r.own);
    for (e, b) in std::mem::take(&mut r.hushed) {
        let Ok((mut g, settings)) = gamepads.get_mut(e) else { continue };
        let s = settings.map(|s| s.get_button_settings(b).clone()).unwrap_or_default();
        let mine = || own.iter().filter(|&&(oe, ob, _)| oe == e && ob == b).map(|o| o.2);
        if !mine().any(|v| v >= s.press_threshold()) {
            g.digital_mut().clear_just_pressed(b);
        }
        if !mine().any(|v| v <= s.release_threshold()) {
            g.digital_mut().clear_just_released(b);
        }
    }
}

/// `keys` made to hold exactly `held`, with `jp` / `jr` its presses and releases this frame.
pub(super) fn force(keys: &mut ButtonInput<KeyCode>, held: &[KeyCode], jp: &[KeyCode], jr: &[KeyCode]) {
    let now: Vec<KeyCode> = keys.get_pressed().copied().collect();
    for k in now.into_iter().filter(|k| !held.contains(k)) {
        keys.release(k);
    }
    for &k in held {
        keys.press(k);
    }
    let pressed: Vec<KeyCode> = keys.get_just_pressed().copied().collect();
    for k in pressed.into_iter().filter(|k| !jp.contains(k)) {
        keys.clear_just_pressed(k);
    }
    let released: Vec<KeyCode> = keys.get_just_released().copied().collect();
    for k in released.into_iter().filter(|k| !jr.contains(k)) {
        keys.clear_just_released(k);
    }
    // a press or release this frame that the state alone doesn't show (pressed and let go within the frame)
    for &k in jp.iter().chain(jr) {
        if keys.just_pressed(k) == jp.contains(&k) && keys.just_released(k) == jr.contains(&k) {
            continue;
        }
        let down = keys.pressed(k);
        if down {
            keys.release(k);
            keys.press(k);
        } else {
            keys.press(k);
            keys.release(k);
        }
        if !jp.contains(&k) {
            keys.clear_just_pressed(k);
        }
        if !jr.contains(&k) {
            keys.clear_just_released(k);
        }
    }
}

#[cfg(test)]
pub(super) fn split_for_test(s: &str) -> (&str, usize) {
    split(s)
}

/// The replay's systems on `frames`, without a recording file or a data folder (tests).
#[cfg(test)]
pub(super) fn plugin_for_test(app: &mut App, frames: Vec<Frame>) {
    *LOADED.lock().unwrap() = Some((Header::default(), frames));
    plugin(app);
}
