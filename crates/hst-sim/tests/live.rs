//! Replays the live ball of a recorded bot match (`fixtures/live/net_s05.bin`, not in git; made by
//! `tools/record_live.py 5 …` from save-state slot 5, court 10) one frame at a time: each frame's ball object is
//! loaded into a `Flight`, stepped once against court 10's collision world (built from the disc: the court model
//! and the grid of props) and compared bit for bit with the next recorded frame: airborne frames and every contact
//! (court, ground around it, walls, net, net cord, the ghost material) must match exactly. Skips when the recording
//! or the disc is absent. Every test runs on each disc present (`fixture::discs`); the European program's own ball
//! (50 Hz gravity) is checked against its own recording.

mod discs;
use hst_data::exe::{self, Release};
use hst_data::fixture::{self, Disc};
use hst_sim::build::Build;
use hst_sim::ball::{Ball, COURTS, Flight, Material, Params, Shot};
use hst_sim::court;

const SAMPLE: usize = 4 + 0x290 + 0x290 + 0x40;
const COURT: usize = 10;

fn f(b: &[u8], o: usize) -> f32 {
    f32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn i(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn v3(b: &[u8], o: usize) -> [f32; 3] {
    [f(b, o), f(b, o + 4), f(b, o + 8)]
}
fn rows(b: &[u8], o: usize) -> [[f32; 4]; 4] {
    std::array::from_fn(|r| std::array::from_fn(|k| f(b, o + 16 * r + 4 * k)))
}

/// The ball object (0x290 bytes from the live ball pointer `*(gm+0x88)`) as a flight and its shot.
fn load(b: &[u8]) -> (Flight, Shot) {
    let ball = Ball { pos: v3(b, 0xe0), vel: v3(b, 0x130), spin: f(b, 0x1a4) };
    let mut fl = Flight::new(ball, rows(b, 0x160), rows(b, 0x1c0));
    fl.frame = i(b, 0xac);
    fl.bounces = i(b, 0x224);
    fl.contacts = i(b, 0x228);
    fl.special_contacts = i(b, 0x22c);
    fl.rolling = b[0xa4] == 2;
    fl.slide = f(b, 0x200);
    let shot = Shot {
        params: Params::default(),
        curve: f(b, 0x254),
        bend: f(b, 0x250),
        side: v3(b, 0x90),
        curve_frames: i(b, 0x260),
        wind: v3(b, 0x240),
        first_bounce_spin: f(b, 0x1a8),
        first_bounce_restitution: f(b, 0x1ac),
        class: b[0x58],
        kind: i(b, 0x5c),
        bounce_turn: f(b, 0x1b0),
    };
    (fl, shot)
}

struct Replay {
    exact: usize,
    /// Contact frames by material (+0x220).
    touches: std::collections::BTreeMap<u8, usize>,
    failures: Vec<String>,
}

/// A `record_live.py` file as (vsync, live ball) samples.
fn samples(data: &[u8]) -> Vec<(i32, &[u8])> {
    data.as_chunks::<SAMPLE>().0.iter().map(|w| (i(w, 0), &w[4..4 + 0x290])).collect()
}

/// Steps every recorded frame pair once against `court` and compares the next frame.
/// `poked`: vsyncs after which the recorder rewrote the ball's velocity (`--aim`); the two frames after are skipped.
fn replay(s: &[(i32, &[u8])], poked: &[i32], court: usize, world: &hst_sim::mesh::World, materials: &[Material], build: Build) -> Replay {
    let mut r = Replay { exact: 0, touches: Default::default(), failures: Vec::new() };
    for w in s.windows(2) {
        let ((va, a), (vsync, b)) = (w[0], w[1]);
        // only frames the ball physically flies: consecutive vsyncs, same shot, in play (+0xa4 0 or 1)
        // and not carried (the server's toss/bounce moves it with zero velocity)
        let carried = |o: &[u8]| v3(o, 0x130) == [0.0; 3];
        if vsync != va + 1 || i(b, 0xac) != i(a, 0xac) + 1 || a[0xa4] > 1 || b[0xa4] > 1 || carried(a) || carried(b) {
            continue;
        }
        if poked.iter().any(|&v| vsync == v + 1 || vsync == v + 2) {
            continue;
        }
        let (mut fl, shot) = load(a);
        fl.build = build;
        fl.step_world(&shot, &COURTS[court], world, materials);
        let want = [v3(b, 0xe0), v3(b, 0x130)].concat();
        let got = [fl.ball.pos, fl.ball.vel].concat();
        let same = (0..6).all(|k| got[k].to_bits() == want[k].to_bits());
        // a contact moves a counter or changes the material of the last contact
        if i(b, 0x224) != i(a, 0x224) || i(b, 0x228) != i(a, 0x228) || i(b, 0x22c) != i(a, 0x22c) || b[0x220] != a[0x220] {
            *r.touches.entry(b[0x220]).or_insert(0) += 1;
        }
        if same {
            r.exact += 1;
        } else {
            r.failures.push(format!("vsync {vsync} material {} pos {:?}: got {got:?} want {want:?}", b[0x220], v3(b, 0xe0)));
        }
    }
    r
}

/// `court`'s collision world and the material table, from `disc`.
fn disc_world(disc: &Disc, court: u32) -> (hst_sim::mesh::World, Vec<Material>) {
    let mut iso = disc.iso();
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
    (court::world(&mut iso, court).unwrap(), court::materials(&exe::Game::new(&cnf, &bin).unwrap()))
}

/// The live ball of each release's recorded bot match, each flying frame loaded and stepped once under that
/// release's build against the court's world from its disc, every frame bit for bit, bounces and net touches
/// included. US: `fixtures/live/net_s05.bin` (slot 5, court 10). European: M177's CPU-only doubles match on its
/// disc (`fixtures/m169/eu-bot-match.bin`, `tools/record_p2m2.py`), at its 50 Hz gravity 9.8 / 2500 per frame² (the
/// 0.003 term of the response unchanged). Japanese: its bot match (`fixtures/m163a1a/jp-bot-match.bin`, slot state
/// `jp-bot-match.p2s` under PCSX2 2.9.179, `tools/record_p2m2.py`; court 2, singles) under its build, and only the
/// frames a second recording of the same match (`jp-bot-match-2.bin`) holds byte for byte: the recorder sometimes
/// reads the Japanese game mid-update (a velocity or a whole ball one frame ahead of its vsync), at different frames
/// on each run, and the game plays the match the same every time (B1103).
#[test]
fn live_ball_frames_match_the_game() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    for disc in discs::present() {
        // (recording, a p2m2 recording (else record_live.py's), build, least bit-exact frames, least contact frames,
        // a second p2m2 recording of the same match: only the frames both hold alike are replayed)
        let (file, p2m2, build, least, touches, again) = match disc.release {
            Release::Us => ("live/net_s05.bin", false, Build::Us, 12000, 0, None),
            Release::Europe => ("m169/eu-bot-match.bin", true, Build::Europe, 8000, 100, None),
            Release::Japan => ("m163a1a/jp-bot-match.bin", true, Build::Japan, 4000, 60, Some("m163a1a/jp-bot-match-2.bin")),
        };
        let Ok(data) = fixture::read(format!("{root}/fixtures/{file}")) else { continue };
        let frames = hst_sim::replay::frames_live(&data);
        let second = match again {
            Some(f) => {
                let Ok(d) = fixture::read(format!("{root}/fixtures/{f}")) else { continue };
                Some(d)
            }
            None => None,
        };
        let (s, court) = if p2m2 {
            let alike = agreeing_frames(second.as_deref());
            (
                frames.iter().filter(|f| alike(f.vsync(), f.live_ball())).map(|f| (f.vsync() as i32, f.live_ball())).collect(),
                frames.last().unwrap().global(0x422f90) as usize,
            )
        } else {
            (samples(&data), COURT)
        };
        let (world, materials) = disc_world(&disc, court as u32);
        let r = replay(&s, &[], court, &world, &materials, build);
        let contacts: usize = r.touches.values().sum();
        eprintln!("{}: {} frames bit-exact; contact frames by material: {:?}", disc.name(), r.exact, r.touches);
        assert!(r.failures.is_empty(), "{}: {} frames diverged:\n{}", disc.name(), r.failures.len(), r.failures[..r.failures.len().min(20)].join("\n"));
        assert!(r.exact > least && contacts > touches, "{}: {} {contacts}", disc.name(), r.exact);
    }
}

/// Whether a frame (vsync, live ball) of one recording is held byte for byte by `second`, another p2m2 recording of
/// the same match; every frame when there is none.
fn agreeing_frames(second: Option<&[u8]>) -> impl Fn(u32, &[u8]) -> bool + '_ {
    let other: Option<std::collections::HashMap<u32, &[u8]>> =
        second.map(|d| hst_sim::replay::frames_live(d).into_iter().map(|f| (f.vsync(), f.live_ball())).collect());
    move |vsync, ball| other.as_ref().is_none_or(|o| o.get(&vsync) == Some(&ball))
}

/// Aimed shots from slot 5 (`record_live.py 5 … --aim`, `fixtures/live/p15/*.bin`): balls into the net post (22),
/// the net (26) and the cord (2) — clipped cords that dribble over, in rallies and on serves, and balls the net stops.
#[test]
fn aimed_net_cord_and_post_hits_match_the_game() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let Ok(dir) = std::fs::read_dir(fixture::path(format!("{root}/fixtures/live/p15"))) else {
        return fixture::skip("fixtures/live/p15");
    };
    let mut files: Vec<_> = dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "bin")).collect();
    files.sort();
    for disc in discs::present() {
        let (world, materials) = disc_world(&disc, COURT as u32);
        let mut touches = std::collections::BTreeMap::new();
        for path in &files {
            let data = std::fs::read(fixture::path(path)).unwrap();
            let poke = std::fs::read_to_string(path.with_extension("bin.poke")).unwrap_or_default();
            let poked: Vec<i32> = poke.lines().filter_map(|l| l.trim().parse().ok()).collect();
            let r = replay(&samples(&data), &poked, COURT, &world, &materials, Build::Us);
            eprintln!("{} {}: {} frames bit-exact; contact frames by material: {:?}", disc.name(), path.display(), r.exact, r.touches);
            assert!(r.failures.is_empty(), "{} {}: {} frames diverged:\n{}", disc.name(), path.display(), r.failures.len(), r.failures[..r.failures.len().min(20)].join("\n"));
            for (m, n) in r.touches {
                *touches.entry(m).or_insert(0) += n;
            }
        }
        for m in [2, 22, 26] {
            assert!(touches.contains_key(&m), "{}: no contact with material {m} recorded: {touches:?}", disc.name());
        }
    }
}

/// The live ball of `1p3goodcpus` (`fixtures/1p3goodcpus.bin`, tools/play_p2m2.py; a doubles match on court
/// 11 with one human): every flying frame bit-exact against court 11's world, including two net-cord balls that
/// drop over the net (vsyncs 19805, 20193) and one that falls back (21615).
#[test]
fn goodcpus_live_ball_matches_the_game() {
    use hst_sim::replay::frames_live;
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let Ok(data) = fixture::read(format!("{root}/fixtures/1p3goodcpus.bin")) else {
        return fixture::skip(format_args!("1p3goodcpus.bin missing, skipped"));
    };
    let frames = frames_live(&data);
    assert_eq!(frames[0].global(0x422f90), 11, "court");
    let s: Vec<(i32, &[u8])> = frames.iter().map(|f| (f.vsync() as i32, f.live_ball())).collect();
    for disc in discs::present() {
        let (world, materials) = disc_world(&disc, 11);
        let r = replay(&s, &[], 11, &world, &materials, Build::Us);
        eprintln!("{}: {} frames bit-exact; contact frames by material: {:?}", disc.name(), r.exact, r.touches);
        assert!(r.failures.is_empty(), "{}: {} frames diverged:\n{}", disc.name(), r.failures.len(), r.failures[..r.failures.len().min(20)].join("\n"));
        assert!(r.exact > 2000 && r.touches.get(&2).is_some_and(|&n| n >= 5), "{}: {:?}", disc.name(), r.touches);
    }
}

/// B39: `1p3goodcpus2` (`fixtures/1p3goodcpus2.bin`, four `tools/play_p2m2.py` segments stitched; a doubles
/// match on court 4 with one human): every flying frame bit-exact, including the five lobs (kind 3) and the six balls that
/// run on into the back fences (material 14) behind either baseline.
#[test]
fn goodcpus2_lobs_and_fence_hits_match_the_game() {
    use hst_sim::replay::frames_live;
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let Ok(data) = fixture::read(format!("{root}/fixtures/1p3goodcpus2.bin")) else {
        return fixture::skip(format_args!("1p3goodcpus2.bin missing, skipped"));
    };
    let frames = frames_live(&data);
    assert_eq!(frames[0].global(0x422f90), 4, "court");
    let s: Vec<(i32, &[u8])> = frames.iter().map(|f| (f.vsync() as i32, f.live_ball())).collect();
    // lob frames in play: the live ball's shot kind (+0x5c) 3, state (+0xa4) 0 or 1
    let lobs = s.iter().filter(|(_, b)| i(b, 0x5c) == 3 && b[0xa4] <= 1).count();
    for disc in discs::present() {
        let (world, materials) = disc_world(&disc, 4);
        let r = replay(&s, &[], 4, &world, &materials, Build::Us);
        eprintln!("{}: {} frames bit-exact, {lobs} lob frames; contact frames by material: {:?}", disc.name(), r.exact, r.touches);
        assert!(r.failures.is_empty(), "{}: {} frames diverged:\n{}", disc.name(), r.failures.len(), r.failures[..r.failures.len().min(20)].join("\n"));
        assert!(r.exact > 2000 && lobs > 100 && r.touches.get(&14).is_some_and(|&n| n >= 6), "{}: {:?}", disc.name(), r.touches);
    }
}

/// B85: the word a net touch pops up — THIP off the cord (rally and serve), THUP into the net, GONG off the post
/// (`research/journal/2026-10-12-b85-net-words/scripts/b85_net_rec.py`, `fixtures/b85/*.bin`: slot 5 with one velocity overwrite, the ball and the game's pop-up
/// object every frame). From the frame after the overwrite the port's ball flies on by itself; every frame its bounce
/// words (`bodyhit::BounceWords`) must be the game's: same texture, same place (bit for bit), same opacity.
#[test]
fn net_touch_words_match_the_game() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    for disc in discs::present() {
        net_touch_words_on(&disc, root);
    }
}

/// [`net_touch_words_match_the_game`] on `disc`.
fn net_touch_words_on(disc: &Disc, root: &str) {
    use hst_sim::bodyhit::BounceWords;
    const SIZE: usize = 4 + 0x290 + 0xf0 + 0x720 + 0x88 + 0x60;
    let (world, materials) = disc_world(disc, COURT as u32);
    // recording, overwrite vsync, the first word's texture (12 + effect kind): the net's (B85), then a wall's and an
    // object's (B134: the ruins' cloth-hung wall, CLOTH, and a wooden prop, WOOD, each the ball's first contact)
    let cases = [
        ("b85/cord_over3", 7864, 14),
        ("b85/serve_let", 7785, 14),
        ("b85/net_low", 7864, 15),
        ("b85/post_back", 7864, 13),
        ("b134/cloth", 7864, 23),
        ("b134/wood", 7864, 24),
    ];
    let mut seen = 0;
    for (name, poke, word) in cases {
        let Ok(data) = fixture::read(format!("{root}/fixtures/{name}.bin")) else {
            fixture::skip(format_args!("{name}.bin missing, skipped"));
            continue;
        };
        let s: Vec<(i32, &[u8], &[u8])> = data.as_chunks::<SIZE>().0.iter().map(|w| (i(w, 0), &w[4..0x294], &w[0x384..0x384 + 0x720])).collect();
        let start = s.iter().position(|f| f.0 == poke + 1).expect("frame after the overwrite");
        let (mut fl, shot) = load(s[start].1);
        let mut words = BounceWords::default();
        let (mut made, mut frames) = (vec![], 0);
        for w in s[start..].windows(2) {
            let ((va, a, _), (vb, b, game)) = (w[0], w[1]);
            // the ball's own flight: consecutive frames of one shot, in play
            if vb != va + 1 || i(b, 0xac) != i(a, 0xac) + 1 || b[0xa4] > 1 {
                break;
            }
            fl.step_world(&shot, &COURTS[COURT], &world, &materials);
            assert_eq!(fl.ball.pos.map(f32::to_bits), v3(b, 0xe0).map(f32::to_bits), "{} {name} vsync {vb}: ball", disc.name());
            words.frame(fl.bounces, fl.landing.0, &fl.landing.1);
            // the game's bounce words: balloon-table row 2 among its entries (0x30 each from +0x150)
            let theirs: Vec<(u8, [f32; 3], f32)> = (0..i(game, 0x6f0 - 0x130) as usize)
                .map(|k| &game[0x20 + 0x30 * k..0x50 + 0x30 * k])
                .filter(|e| e[0x29] == 2)
                .map(|e| (e[0x1c], v3(e, 0), f(e, 0x18)))
                .collect();
            let ours: Vec<(u8, [f32; 3], f32)> = words.pops.iter().map(|p| (12 + p.effect, p.pos, p.alpha)).collect();
            assert_eq!(ours, theirs, "{} {name} vsync {vb}: words", disc.name());
            frames += 1;
            for o in ours {
                if !made.contains(&o.0) {
                    made.push(o.0);
                }
            }
        }
        assert_eq!(made.first(), Some(&word), "{} {name}: the first word", disc.name());
        eprintln!("{name}: {frames} frames, words {made:?}");
        seen += 1;
    }
    eprintln!("{}: {seen} net, wall and object touches checked", disc.name());
}

#[test]
fn every_court_builds_its_world() {
    for disc in discs::present() {
        let mut iso = disc.iso();
        for n in 1..=11 {
            let w = court::world(&mut iso, n).unwrap();
            assert!(!w.models[0].tris.is_empty(), "{}: court {n} has no collision triangles", disc.name());
        }
    }
}

#[test]
fn a_court_mod_keeps_only_the_ground_and_net() {
    // game space, Y down: the ball's centre 1 m up, radius 3.5 cm
    let (r, at) = (0.035, |x: f32, y: f32, z: f32| [x, y, z, 1.0]);
    for disc in discs::present() {
        let (mut iso, d) = (disc.iso(), disc.name());
        for n in 1..=11 {
            let w = court::open(court::world(&mut iso, n).unwrap());
            assert!(w.sweep(at(1.0, -1.0, 5.0), at(1.0, 0.5, 5.0), r, &[]).is_some(), "{d}: court {n}: no ground");
            assert!(w.sweep(at(1.0, -0.5, 3.0), at(1.0, -0.5, -3.0), r, &[]).is_some(), "{d}: court {n}: no net");
            // out past the baselines and the sidelines: the disc's walls, stands and trees are gone
            for (from, to) in [(at(0.0, -1.0, 13.0), at(0.0, -1.0, 80.0)), (at(0.0, -1.0, -13.0), at(0.0, -1.0, -80.0)), (at(7.0, -1.0, 5.0), at(80.0, -1.0, 5.0)), (at(-7.0, -1.0, 5.0), at(-80.0, -1.0, 5.0))] {
                assert!(w.sweep(from, to, r, &[]).is_none(), "{d}: court {n}: a wall toward {to:?}");
            }
        }
    }
}

#[test]
fn net_touch_keeps_the_predicted_contacts() {
    // On a net touch the game re-seeds its predicted path (`*(gm+0x98)`, the second ball object of each sample)
    // from the live ball but keeps the court contacts the old prediction had reached: in a rally those are 2,
    // past every contact search, so a net cord that drops over goes unplayed and wins the point for the hitter.
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let Ok(data) = fixture::read(format!("{root}/fixtures/live/net_s05.bin")) else {
        return fixture::skip(format_args!("recording missing, skipped"));
    };
    let s: Vec<&[u8]> = data.as_chunks::<SAMPLE>().0.iter().map(|s| s.as_slice()).collect();
    fn live(w: &[u8]) -> &[u8] {
        &w[4..4 + 0x290]
    }
    fn pred(w: &[u8]) -> &[u8] {
        &w[4 + 0x290..4 + 0x520]
    }
    let mut seen = 0;
    for k in 1..s.len() {
        let (a, b) = (live(s[k - 1]), live(s[k]));
        if i(a, 0x22c) != 0 || i(b, 0x22c) == 0 || i(s[k], 0) != i(s[k - 1], 0) + 1 {
            continue;
        }
        // the hit: the last sample before the touch whose shot frame is 0
        let Some(h) = (0..k).rev().find(|&h| i(live(s[h]), 0xac) == 0) else { continue };
        let (hit, shot) = load(live(s[h]));
        let t = i(a, 0xac) as u32;
        let want = i(pred(s[k]), 0x228);
        eprintln!("vsync {} t {t}: predictor contacts {want}, live {}", i(s[k], 0), i(b, 0x228));
        assert_eq!(hit.predicted_contacts(&shot, &COURTS[COURT], t), want, "vsync {}", i(s[k], 0));
        seen += 1;
    }
    assert!(seen >= 8);
}
