use super::file::{self, Frame, Header, ModLine, PadEvent, Typed};
use bevy::input::ButtonInput;
use bevy::input::gamepad::{GamepadAxis, GamepadButton};
use bevy::input::keyboard::{Key, KeyCode};

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("hst-bugrec-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn frames() -> Vec<Frame> {
    vec![
        Frame { d: 0, ..Default::default() },
        Frame { d: 16_666_667, c: true, w: Some([1280.0, 720.0, 1.0]), ..Default::default() },
        Frame {
            d: 16_700_001,
            k: Some(vec![KeyCode::Enter]),
            jp: vec![KeyCode::Enter],
            t: vec![Typed { code: KeyCode::KeyA, key: Key::Character("a".into()), down: true, text: Some("a".into()), repeat: false }],
            p: vec![
                PadEvent::On { pad: 0, name: "Pad".into(), vendor: Some(0x54c), product: None },
                PadEvent::B { pad: 0, b: GamepadButton::South, v: 1.0 },
                PadEvent::A { pad: 0, a: GamepadAxis::LeftStickX, v: -0.5 },
                PadEvent::Off { pad: 0 },
            ],
            ..Default::default()
        },
        Frame { d: 16_000_000, k: Some(vec![]), jr: vec![KeyCode::Enter], ..Default::default() },
    ]
}

/// A recording reads back as written, chunk by chunk, and a chunk cut short (a crash mid-write) is dropped.
#[test]
fn recording_round_trips() {
    let d = scratch("round");
    let path = d.join("1-1.hstrec");
    let h = Header { format: file::FORMAT, build: "0.1 abc".into(), seed: 42, unix_micros: 7, utc_offset: 3600, settings: "music = on\n".into(), mods: vec![ModLine { dir: "x".into(), kind: "court".into(), version: "2".into() }], files: vec![("gauntlet.json".into(), b"{}".to_vec())], ..Default::default() };
    file::create(&path, &h).unwrap();
    let f = frames();
    file::append(&path, &(f[..2].iter().map(file::line).collect::<Vec<_>>().join("\n") + "\n")).unwrap();
    file::append(&path, &(f[2..].iter().map(file::line).collect::<Vec<_>>().join("\n") + "\n")).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(file::parse(&bytes).unwrap(), (h.clone(), f.clone()));
    let cut = &bytes[..bytes.len() - 3];
    assert_eq!(file::parse(cut).unwrap(), (h, f[..2].to_vec()));
}

/// An idle frame is a short line: a recording stays small.
#[test]
fn idle_frames_are_short() {
    assert_eq!(file::line(&Frame { d: 16_666_667, ..Default::default() }), r#"{"d":16666667}"#);
}

/// Only the newest recordings stay, by their start time.
#[test]
fn keeps_the_newest() {
    let d = scratch("keep");
    for n in ["9-1", "10-1", "100-2", "11-3"] {
        std::fs::write(d.join(format!("{n}.hstrec")), b"").unwrap();
    }
    std::fs::write(d.join("other.txt"), b"").unwrap();
    file::keep_newest(&d, 2);
    let left: Vec<_> = file::listed(&d).iter().map(|p| p.file_stem().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(left, ["11-3", "100-2"]);
    assert!(d.join("other.txt").exists());
}

/// The data folder's snapshot leaves the store token, logs and caches out.
#[test]
fn snapshot_skips_secrets_and_noise() {
    for n in ["settings.txt", "online.txt", "saves/gauntlet.json", "saves/a.sav", "picks.txt"] {
        assert!(file::wanted_for_test(n), "{n}");
    }
    for n in ["hf-token.txt", "hst-log.txt", "hst-log-previous.txt", "pipelines.json", "mods-store.json", "desync-1-host.json", "disc.pack", "mods/x/mod.json"] {
        assert!(!file::wanted_for_test(n), "{n}");
    }
    let d = scratch("snap");
    std::fs::create_dir_all(d.join("saves")).unwrap();
    std::fs::write(d.join("settings.txt"), "a").unwrap();
    std::fs::write(d.join("hf-token.txt"), "secret").unwrap();
    std::fs::write(d.join("saves/gauntlet.json"), "{}").unwrap();
    let names: Vec<_> = file::snapshot(&d).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["saves/gauntlet.json", "settings.txt"]);
}

/// A report zips about.txt and the recordings, and a replay finds them in it.
#[test]
fn report_zip_round_trips() {
    let entries = vec![("about.txt".to_string(), b"build".to_vec()), ("recordings/1-1.hstrec".to_string(), vec![1, 2, 3]), ("recordings/2-1.hstrec".to_string(), vec![4])];
    let z = super::report::zip(&entries);
    assert!(super::report::is_report(&z));
    assert_eq!(super::report::unzip(&z).unwrap(), entries);
    assert_eq!(super::report::recordings(&z).unwrap(), entries[1..].to_vec());
}

/// A report on disk holds this data folder's recordings; `HST_REPLAY=REPORT#N` picks the N-th newest.
#[test]
fn report_saves_and_replays() {
    let d = scratch("report");
    std::fs::create_dir_all(d.join(super::DIR)).unwrap();
    std::fs::write(d.join("settings.txt"), "music = off\n").unwrap();
    for (name, seed) in [("1-1", 1), ("2-1", 2)] {
        file::create(&d.join(super::DIR).join(format!("{name}.hstrec")), &Header { seed, ..Default::default() }).unwrap();
    }
    let path = super::report::save(&d, "0.1 test").unwrap();
    assert!(path.starts_with(d.join(super::report::DIR)));
    let z = std::fs::read(&path).unwrap();
    let about = String::from_utf8(super::report::unzip(&z).unwrap()[0].1.clone()).unwrap();
    assert!(about.contains("build: 0.1 test") && about.contains("music = off"), "{about}");
    assert_eq!(super::replay::load(&path, 0).unwrap().0.seed, 2);
    assert_eq!(super::replay::load(&path, 1).unwrap().0.seed, 1);
    assert_eq!(super::replay::split_for_test("a.zip#1"), ("a.zip", 1));
    assert_eq!(super::replay::split_for_test("a#b.hstrec"), ("a#b.hstrec", 0));
}

/// The replay's keys end up held, pressed and released exactly as recorded, whatever the keyboard said.
#[test]
fn forced_keys_match_the_recording() {
    use KeyCode::*;
    let check = |start: &[KeyCode], held: &[KeyCode], jp: &[KeyCode], jr: &[KeyCode]| {
        let mut k = ButtonInput::<KeyCode>::default();
        for &s in start {
            k.press(s);
        }
        k.clear();
        k.press(Escape);
        super::replay::force(&mut k, held, jp, jr);
        let mut got: Vec<_> = k.get_pressed().copied().collect();
        file::sort_keys(&mut got);
        let mut want = held.to_vec();
        file::sort_keys(&mut want);
        assert_eq!(got, want);
        for key in [Enter, Escape, ArrowUp, Space] {
            assert_eq!(k.just_pressed(key), jp.contains(&key), "{key:?} pressed");
            assert_eq!(k.just_released(key), jr.contains(&key), "{key:?} released");
        }
    };
    check(&[], &[Enter], &[Enter], &[]);
    check(&[Enter], &[], &[], &[Enter]);
    check(&[Enter], &[Enter], &[], &[]);
    // tapped within one frame
    check(&[], &[], &[Space], &[Space]);
    // let go and pressed again within one frame
    check(&[ArrowUp], &[ArrowUp], &[ArrowUp], &[ArrowUp]);
    // held through a loading screen's hush: held, no press
    check(&[], &[ArrowUp], &[], &[]);
}

/// The dice on one seed draw the same run of numbers, and different seeds different ones.
#[test]
fn dice_follow_the_seed() {
    let run = |seed: u64| (0..4).map(|n| super::mix(seed ^ super::mix(n))).collect::<Vec<_>>();
    assert_eq!(run(5), run(5));
    assert_ne!(run(5), run(6));
    assert!(run(5).windows(2).all(|w| w[0] != w[1]));
}

/// B888: a stand-in for a match: a pad's ○ puts a loading screen up for `cover` frames (as long as this machine takes),
/// and from when it goes down, each frame's ✕ press, ✕ held and stick go in the trace. The loading screen drops
/// presses as `mode::hush` does.
mod pad_match {
    use super::super::{Keys, file::Frame, file::PadEvent};
    use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
    use bevy::prelude::*;

    #[derive(Resource, Default)]
    pub struct Toy {
        pub cover: u32,
        left: u32,
        started: bool,
        pub trace: Vec<(u32, bool, bool, f32)>,
        since: u32,
    }

    fn play(mut toy: ResMut<Toy>, pads: Query<&Gamepad>) {
        let Some(g) = pads.iter().next() else { return };
        if toy.left > 0 {
            toy.left -= 1;
            return;
        }
        if !toy.started {
            if g.just_pressed(GamepadButton::East) {
                (toy.started, toy.left) = (true, toy.cover);
            }
            return;
        }
        let at = toy.since;
        toy.since += 1;
        toy.trace.push((at, g.just_pressed(GamepadButton::South), g.pressed(GamepadButton::South), g.left_stick().x));
    }

    fn hush(toy: Res<Toy>, mut pads: Query<&mut Gamepad>) {
        if toy.left > 0 {
            for mut g in &mut pads {
                g.digital_mut().clear();
            }
        }
    }

    pub fn app(cover: u32) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
        app.insert_resource(Toy { cover, ..default() });
        app.configure_sets(PreUpdate, Keys.after(bevy::input::InputSystems));
        app.add_systems(PreUpdate, hush.after(Keys));
        app.add_systems(Update, play);
        app.add_systems(Last, |toy: Res<Toy>| super::super::set_covered(toy.left > 0));
        super::super::set_covered(false);
        app
    }

    /// The player's pad, frame by frame: ○ starts the match, ✕ is pressed under its loading screen, then the stick and
    /// ✕ in play.
    pub fn script(frame: usize) -> Vec<PadEvent> {
        let b = |b, v| PadEvent::B { pad: 0, b, v };
        match frame {
            0 => vec![PadEvent::On { pad: 0, name: "Pad".into(), vendor: None, product: None }],
            3 => vec![b(GamepadButton::East, 1.0)],
            4 => vec![b(GamepadButton::East, 0.0)],
            15 => vec![b(GamepadButton::South, 1.0)],
            16 => vec![b(GamepadButton::South, 0.0)],
            20 => vec![b(GamepadButton::South, 1.0)],
            30 => vec![PadEvent::A { pad: 0, a: GamepadAxis::LeftStickX, v: 0.8 }],
            32 => vec![b(GamepadButton::South, 0.0)],
            33 => vec![b(GamepadButton::South, 1.0)],
            36 => vec![b(GamepadButton::South, 0.0), PadEvent::A { pad: 0, a: GamepadAxis::LeftStickX, v: 0.0 }],
            _ => vec![],
        }
    }

    /// The played run: the script's events as the pad backend writes them, each frame recorded as `capture` does.
    pub fn record(app: &mut App, frames: usize) -> Vec<Frame> {
        let pad = app.world_mut().spawn_empty().id();
        let mut out = Vec::new();
        for n in 0..frames {
            let f = Frame { d: 1_000_000_000 / 120, c: super::super::covered(), p: script(n), ..default() };
            for e in &f.p {
                super::super::write_pad(app.world_mut(), pad, e);
            }
            out.push(f);
            app.update();
        }
        out
    }
}

/// B888: a recorded match with pad input plays back the same, though this machine's loading screen is shorter: the
/// match sees the same presses, holds and stick on the same frames after it, and a press the recording's loading
/// screen dropped stays dropped (it went in live before, and the replay went its own way).
#[test]
fn recorded_pad_match_plays_back_the_same() {
    let _one = GLOBALS.lock().unwrap_or_else(|e| e.into_inner());
    let mut live = pad_match::app(20);
    let frames = pad_match::record(&mut live, 50);
    let want = std::mem::take(&mut live.world_mut().resource_mut::<pad_match::Toy>().trace);
    assert!(want.iter().any(|t| t.1) && want.iter().any(|t| t.3 > 0.5), "{want:?}");
    let mut replay = pad_match::app(8);
    super::replay::plugin_for_test(&mut replay, frames);
    for _ in 0..80 {
        replay.update();
    }
    let got = &replay.world().resource::<pad_match::Toy>().trace;
    let n = want.len();
    assert!(got.len() >= n, "{} frames played, {n} recorded", got.len());
    assert_eq!(&got[..n], &want[..]);
}

/// Tests that set the replay's or the loading screen's globals run one at a time.
static GLOBALS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn mod_dir(root: &std::path::Path, dir: &str, id: &str, version: &str) -> std::path::PathBuf {
    let d = root.join(dir);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("mod.json"), format!(r#"{{"id":"{id}","version":"{version}"}}"#)).unwrap();
    d
}

/// B890: a match's setup names its mods by id and version, a folder's and an id flag's alike.
#[test]
fn match_setup_names_its_mods() {
    use super::match_start::{MatchMod, MatchStart};
    let d = scratch("match-mods");
    let x = mod_dir(&d, "x-folder", "x", "2");
    mod_dir(&d, "court-folder", "c", "1.1");
    let flags: Vec<String> = ["--singles", "--slot-mod", "1", &x.to_string_lossy(), "--court-mod-id", "c", "--pads", "0,-"].iter().map(|s| s.to_string()).collect();
    let s = MatchStart::of(&flags, &d, 7, 9);
    assert_eq!(s.mods, [MatchMod { at: 3, id: "x".into(), version: "2".into(), dir: "x-folder".into() }, MatchMod { at: 5, id: "c".into(), version: "1.1".into(), dir: "court-folder".into() }]);
    assert_eq!((s.draws, s.live), (7, 9));
    // elsewhere, the same mods in other folders, beside other versions: the flags point at the right ones
    let e = scratch("match-mods-here");
    mod_dir(&e, "old-x", "x", "1");
    let new_x = mod_dir(&e, "renamed-x", "x", "2.0");
    let c = mod_dir(&e, "c", "c", "1.1");
    let got = s.resolve(&e, &mut |m| Err(format!("{} asked of the store", m.id))).unwrap();
    assert_eq!(got[3], new_x.to_string_lossy());
    assert_eq!(&got[4..6], ["--court-mod".to_string(), c.to_string_lossy().into_owned()]);
    // one this machine lacks at that version: the store's copy, or why not
    std::fs::write(new_x.join("mod.json"), r#"{"id":"x","version":"3"}"#).unwrap();
    let fetched = mod_dir(&d, "fetched", "x", "2");
    assert_eq!(s.resolve(&e, &mut |_| Ok(fetched.clone())).unwrap()[3], fetched.to_string_lossy());
    let why = s.resolve(&e, &mut |_| Err("not in the store".into())).unwrap_err();
    assert!(why.contains("mod x (x-folder) version 2") && why.contains("not in the store"), "{why}");
}

/// B890: a stand-in for the game: menus a pad moves through (↓ picks the character, ✕ starts), a loading screen, then
/// a match whose points fall by the seed the setup took (from the menus' frames, as the game's from the menus' draws)
/// and the pad, played to 4 points. The match's mod must be at the version the recording had.
mod match_toy {
    use super::super::{Keys, file::Frame, file::PadEvent, match_start};
    use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
    use bevy::prelude::*;

    #[derive(Default, PartialEq, Debug, Clone, Copy)]
    pub enum Phase {
        #[default]
        Menu,
        Cover(u32),
        Match,
        Over,
    }

    #[derive(Resource, Default)]
    pub struct Toy {
        pub cover: u32,
        pub phase: Phase,
        cursor: u32,
        menu_frames: u32,
        pub flags: Vec<String>,
        /// The menus started the match / the setup took its seed (what the recorder writes on the next frame).
        pub started: Option<Vec<String>>,
        pub seeded: Option<u32>,
        /// A replay of the match alone: the recorded seed.
        pub given: Option<u32>,
        pub mod_root: std::path::PathBuf,
        seed: u32,
        pub ticks: u32,
        pub score: [u32; 2],
    }

    fn play(mut toy: ResMut<Toy>, pads: Query<&Gamepad>) {
        let Some(g) = pads.iter().next() else { return };
        match toy.phase {
            Phase::Menu => {
                toy.menu_frames += 1;
                if g.just_pressed(GamepadButton::DPadDown) {
                    toy.cursor += 1;
                }
                if g.just_pressed(GamepadButton::South) {
                    let x = toy.mod_root.join("x");
                    toy.flags = vec!["--chars".into(), toy.cursor.to_string(), "--slot-mod".into(), "0".into(), x.to_string_lossy().into_owned()];
                    toy.started = Some(toy.flags.clone());
                    toy.phase = Phase::Cover(toy.cover);
                }
            }
            Phase::Cover(0) => {
                let x = std::path::PathBuf::from(&toy.flags[4]);
                assert_eq!(match_start::identity(&x), ("x".to_string(), "2".to_string()), "the match's mod");
                toy.seed = toy.given.unwrap_or(super::super::mix(u64::from(toy.menu_frames * 31 + toy.cursor)) as u32);
                toy.seeded = Some(toy.seed);
                toy.phase = Phase::Match;
            }
            Phase::Cover(n) => toy.phase = Phase::Cover(n - 1),
            Phase::Match => {
                toy.ticks += 1;
                if g.just_pressed(GamepadButton::South) {
                    let side = (super::super::mix(u64::from(toy.seed ^ toy.ticks)) & 1) as usize ^ usize::from(g.left_stick().x > 0.5);
                    toy.score[side] += 1;
                    if toy.score[side] == 4 {
                        toy.phase = Phase::Over;
                    }
                }
            }
            Phase::Over => {}
        }
    }

    fn hush(toy: Res<Toy>, mut pads: Query<&mut Gamepad>) {
        if matches!(toy.phase, Phase::Cover(_)) {
            for mut g in &mut pads {
                g.digital_mut().clear();
            }
        }
    }

    pub fn app(cover: u32, phase: Phase, mod_root: std::path::PathBuf) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
        app.insert_resource(Toy { cover, phase, mod_root, ..default() });
        app.configure_sets(PreUpdate, Keys.after(bevy::input::InputSystems));
        app.add_systems(PreUpdate, hush.after(Keys));
        app.add_systems(Update, play);
        app.add_systems(Last, |toy: Res<Toy>| super::super::set_covered(matches!(toy.phase, Phase::Cover(_))));
        super::super::set_covered(false);
        app
    }

    /// The player's pad: ↓ twice in the menus, ✕ to start, ✕ under the loading screen, then ✕ every 6 frames with the
    /// stick pushed now and then.
    pub fn script(frame: usize) -> Vec<PadEvent> {
        let b = |b, v| PadEvent::B { pad: 0, b, v };
        match frame {
            0 => vec![PadEvent::On { pad: 0, name: "Pad".into(), vendor: None, product: None }],
            3 | 6 => vec![b(GamepadButton::DPadDown, 1.0)],
            4 | 7 => vec![b(GamepadButton::DPadDown, 0.0)],
            10 | 18 => vec![b(GamepadButton::South, 1.0)],
            11 | 19 => vec![b(GamepadButton::South, 0.0)],
            50 => vec![PadEvent::A { pad: 0, a: GamepadAxis::LeftStickX, v: 0.9 }],
            80 => vec![PadEvent::A { pad: 0, a: GamepadAxis::LeftStickX, v: 0.0 }],
            n if n >= 40 && n % 6 == 0 => vec![b(GamepadButton::South, 1.0)],
            n if n >= 40 && n % 6 == 2 => vec![b(GamepadButton::South, 0.0)],
            _ => vec![],
        }
    }

    /// The played session, recorded as `capture` does: each frame's pad events, and the match's start and seed on the
    /// frame after they happened.
    pub fn record(app: &mut App, frames: usize) -> Vec<Frame> {
        let pad = app.world_mut().spawn_empty().id();
        let mut out = Vec::new();
        for n in 0..frames {
            let mut toy = app.world_mut().resource_mut::<Toy>();
            let root = toy.mod_root.join("mods");
            let m = toy.started.take().map(|flags| Box::new(match_start::MatchStart::of(&flags, &root, 0, 0)));
            let ms = toy.seeded.take().map(|shared| match_start::MatchSeed { rand: Default::default(), shared });
            let f = Frame { d: 1_000_000_000 / 120, c: super::super::covered(), p: script(n), m, ms, ..default() };
            for e in &f.p {
                super::super::write_pad(app.world_mut(), pad, e);
            }
            out.push(f);
            app.update();
        }
        out
    }
}

/// B890: a match recorded after the menus, played again alone (`--match 1`) on a machine whose mods are in other
/// folders beside other versions and whose loading screen is shorter: the same score on the same tick.
#[test]
fn one_match_replays_with_other_mods() {
    use match_toy::{Phase, Toy};
    let _one = GLOBALS.lock().unwrap_or_else(|e| e.into_inner());
    let player = scratch("match-player");
    mod_dir(&player, "x", "x", "2");
    let mut live = match_toy::app(20, Phase::Menu, player.clone());
    let frames = match_toy::record(&mut live, 260);
    let toy = live.world().resource::<Toy>();
    assert_eq!(toy.phase, Phase::Over, "the recorded match ends ({:?})", toy.score);
    let want = (toy.score, toy.ticks);

    // the developer's mods: the same one renamed, an older copy and another mod
    let dev = scratch("match-dev");
    mod_dir(&dev, "x-1", "x", "1");
    mod_dir(&dev, "x-renamed", "x", "2");
    mod_dir(&dev, "y", "y", "5");
    let starts = super::match_start::starts(&frames);
    assert_eq!(starts.len(), 1);
    let (start, seed, cut) = super::match_start::cut(&frames, starts[0]).unwrap();
    assert!(cut.len() < frames.len() - 10, "the menus' frames are left out");
    let flags = start.resolve(&dev, &mut |m| Err(format!("{} asked of the store", m.id))).unwrap();

    let mut replay = match_toy::app(6, Phase::Cover(6), dev.clone());
    {
        let mut toy = replay.world_mut().resource_mut::<Toy>();
        toy.flags = flags;
        toy.given = Some(seed.expect("the seed recorded").shared);
    }
    super::replay::plugin_for_test(&mut replay, cut);
    for _ in 0..400 {
        replay.update();
    }
    let toy = replay.world().resource::<Toy>();
    assert_eq!((toy.score, toy.ticks), want);
}

/// B891: a stand-in for the match intro: the loading screen lifts partway through a frame (after the replay has picked
/// the frame it plays), after as many frames as this machine takes; then an intro clock (the real clock's frame
/// times, as `play::intro`'s) runs a few 60 Hz ticks, paused as the intro is, and from its end each frame's ✕ press
/// and hold go in the trace.
mod intro_toy {
    use super::super::{Keys, file::Frame, file::PadEvent};
    use bevy::input::gamepad::{Gamepad, GamepadButton};
    use bevy::prelude::*;

    const TICKS: u32 = 3;

    #[derive(Resource, Default)]
    pub struct Toy {
        left: u32,
        acc: f32,
        ticks: u32,
        pub trace: Vec<(u32, bool, bool)>,
        since: u32,
    }

    fn lift(mut toy: ResMut<Toy>) {
        toy.left = toy.left.saturating_sub(1);
    }

    fn intro(mut toy: ResMut<Toy>, time: Res<Time<Real>>, pads: Query<&Gamepad>) {
        let tick = 1.0 / 60.0;
        if toy.ticks < TICKS {
            // the intro's pause: under the loading screen now or as the frame began
            let paused = toy.left > 0 || super::super::covered();
            if !paused {
                toy.acc += time.delta_secs();
                while toy.acc >= tick && toy.ticks < TICKS {
                    toy.acc -= tick;
                    toy.ticks += 1;
                }
            }
            return;
        }
        let Some(g) = pads.iter().next() else { return };
        let at = toy.since;
        toy.since += 1;
        toy.trace.push((at, g.just_pressed(GamepadButton::South), g.pressed(GamepadButton::South)));
    }

    pub fn app(cover: u32) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
        app.insert_resource(Toy { left: cover, ..default() });
        app.configure_sets(PreUpdate, Keys.after(bevy::input::InputSystems));
        app.add_systems(Update, (lift, intro).chain());
        app.add_systems(Last, |toy: Res<Toy>| super::super::set_covered(toy.left > 0));
        super::super::set_covered(true);
        app
    }

    /// ✕ pressed for a frame or two now and then, from before the intro ends.
    fn script(frame: usize) -> Vec<PadEvent> {
        let b = |v| vec![PadEvent::B { pad: 0, b: GamepadButton::South, v }];
        match frame {
            0 => vec![PadEvent::On { pad: 0, name: "Pad".into(), vendor: None, product: None }],
            f if f >= 18 && f % 3 == 0 => b(1.0),
            f if f >= 18 && f % 3 == 1 => b(0.0),
            _ => vec![],
        }
    }

    /// The played run, its frames uneven (so which frame's time the intro counts shows), recorded as `capture` does.
    pub fn record(app: &mut App, frames: usize) -> Vec<Frame> {
        let pad = app.world_mut().spawn_empty().id();
        let mut out = Vec::new();
        for n in 0..frames {
            let d = if n % 2 == 0 { 4_000_000 } else { 13_000_000 };
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_nanos(d)));
            let f = Frame { d, c: super::super::covered(), p: script(n), ..default() };
            for e in &f.p {
                super::super::write_pad(app.world_mut(), pad, e);
            }
            out.push(f);
            app.update();
        }
        out
    }
}

/// B891: the intro after a loading screen counts the same frames in a replay whose loading screen lifts sooner or later
/// (a frame of the machine's own: counted, it started the match a tick off and every press after landed on another
/// tick), so the match after it sees the same presses on the same frames.
#[test]
fn intro_after_the_loading_screen_counts_the_same_frames() {
    let _one = GLOBALS.lock().unwrap_or_else(|e| e.into_inner());
    let mut live = intro_toy::app(10);
    let frames = intro_toy::record(&mut live, 60);
    let want = std::mem::take(&mut live.world_mut().resource_mut::<intro_toy::Toy>().trace);
    assert!(want.iter().any(|t| t.1), "{want:?}");
    for cover in [4, 7, 10, 13] {
        let mut replay = intro_toy::app(cover);
        super::replay::plugin_for_test(&mut replay, frames.clone());
        for _ in 0..90 {
            replay.update();
        }
        let got = &replay.world().resource::<intro_toy::Toy>().trace;
        let n = want.len();
        assert!(got.len() >= n, "cover {cover}: {} frames played, {n} recorded", got.len());
        assert_eq!(&got[..n], &want[..], "cover {cover}");
    }
}
