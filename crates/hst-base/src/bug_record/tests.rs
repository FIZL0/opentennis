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
