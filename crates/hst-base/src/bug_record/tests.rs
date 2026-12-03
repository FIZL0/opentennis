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
    use bevy::prelude::*;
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
