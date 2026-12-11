//! The smash burst against a recorded bot doubles match on court 10 (`fixtures/b680/smash_c10.bin`): a smash lands
//! at its first bounce, and from the ball and its contact record the port throws its 30 clods with the same draws
//! of the sound manager's generator, leaving it in the game's state, and every clod's position, speed, size and cell
//! match the game's bit for bit over the burst's life.

mod discs;
mod common;

use common::exes;
use hst_data::{exe, fixture};
use hst_sim::effect::{BounceBits, Contact, DebrisCourt};
use hst_sim::weather::Mt;

fn f(b: &[u8], o: usize) -> f32 {
    f32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn u(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn v4(b: &[u8], o: usize) -> [f32; 4] {
    std::array::from_fn(|k| f(b, o + 4 * k))
}

// Per frame: vsync 4, ball 0x290, sound generator 0x9c8, first contact records 0xf0 (zeros while it has none), the
// smash clods 0x1120 (30 clods of 0x90 from +0x20: alive +0, position +0x40, speed +0x50, size +0x60, cell +0x64).
const BALL: usize = 4;
const MT: usize = BALL + 0x290;
const CONTACTS: usize = MT + 0x9c8;
const CLODS: usize = CONTACTS + 0xf0;
const SIZE: usize = CLODS + 0x1120;

#[test]
fn a_smash_landing_throws_the_games_clods() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let Ok(data) = fixture::read(format!("{root}/fixtures/b680/smash_c10.bin")) else {
        return fixture::skip("b680/smash_c10.bin absent, skipped");
    };
    for (d, (cnf, bin)) in exes() {
        eprintln!("on {d}");
        smash_landing_on(&data, &exe::Game::new(&cnf, &bin).unwrap());
    }
}

/// [`a_smash_landing_throws_the_games_clods`] on one disc's program `game`.
fn smash_landing_on(data: &[u8], game: &exe::Game) {
    let (table, dive) = (game.bounce_debris(), game.foot().debris);
    let materials = hst_sim::court::materials(game);
    let court = u(data, 0) as usize;
    let fc = &game.foot().courts[court];
    let ground = DebrisCourt { grass: fc.grass, clay: fc.clay, court };
    let frames: Vec<&[u8]> = data[4..].as_chunks::<SIZE>().0.iter().map(|s| s.as_slice()).collect();
    let mt = |b: &[u8]| Mt::from_ram(&b[MT..]);
    let mut bits = BounceBits::default();
    let mut thrown = 0;
    for w in frames.windows(2) {
        let (prev, b) = (w[0], w[1]);
        let ball = &b[BALL..];
        let bounces = u(ball, 0x224) as i32;
        let c = &b[CONTACTS..];
        let first = (c.iter().any(|&x| x != 0)).then(|| Contact {
            point: v4(c, 0x10),
            vel: v4(c, 0x20),
            normal: v4(c, 0x30),
            court: materials[c[0x40] as usize].court,
        });
        let pos = v4(ball, 0xe0);
        let mut g = mt(prev);
        let mut draws = 0;
        // the recording is of a smash rally: its first bounce is the smash landing
        bits.tick(&table, &dive, ground, bounces, first.as_ref(), [pos[0], pos[1], pos[2]], false, true, &mut || {
            draws += 1;
            g.next()
        });
        if draws > 0 {
            thrown += 1;
            assert_eq!(draws, 120, "vsync {}", u(b, 0));
            let want = mt(b);
            assert_eq!((g.0.0, g.0.1), (want.0.0, want.0.1), "generator after the throw, vsync {}", u(b, 0));
        }
        let pool = &b[CLODS..];
        let v = u(b, 0);
        for (k, s) in bits.smash.iter().enumerate() {
            let e = &pool[0x20 + k * 0x90..];
            assert_eq!(s.alive, e[0] != 0, "clod {k} alive, vsync {v}");
            if thrown == 0 {
                continue;
            }
            let got = [s.m[3], s.vel].concat().into_iter().chain([s.size]).map(f32::to_bits).collect::<Vec<_>>();
            let want = [v4(e, 0x40), v4(e, 0x50)].concat().into_iter().chain([f(e, 0x60)]).map(f32::to_bits).collect::<Vec<_>>();
            assert_eq!(got, want, "clod {k} position, speed, size, vsync {v}");
            assert_eq!(s.cell, [u(e, 0x64) as i32, u(e, 0x68) as i32], "clod {k} cell, vsync {v}");
        }
    }
    assert_eq!(thrown, 1);
    assert!(!bits.smash_live, "the clods have all landed by the end of the recording");
}

/// B991: an instant replay's first bounce on grass, recorded from the original with the first point's replay forced
/// (`research/b991_replay_debris.py`, `fixtures/b991/replay_grass.bin`). From the ball, its contact record, the sound
/// manager's generator, the C library's `rand()` and the wind, the port throws the game's 30 blades and ages them
/// as it does: every blade's matrix, speed, size, cell and spins bit for bit, frame by frame.
#[test]
fn a_replay_bounce_throws_the_games_grass_blades() {
    replay_bounce("replay_grass.bin", 1);
}

fn replay_bounce(name: &str, kind: i32) {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let Ok(data) = fixture::read(format!("{root}/fixtures/b991/{name}")) else {
        return fixture::skip("b991 recording absent, skipped");
    };
    for (d, (cnf, bin)) in exes() {
        eprintln!("on {d}");
        replay_bounce_on(&data, kind, &exe::Game::new(&cnf, &bin).unwrap());
    }
}

/// [`replay_bounce`] of recording `data` on one disc's program `game`.
fn replay_bounce_on(data: &[u8], kind: i32, game: &exe::Game) {
    // Per frame: vsync 4 + 4 pad, ball 0x290, sound generator 0x9c8, rand() 8, first contact records 0xf0, the
    // debris object's head 0x80, then the pool the bounce fills (30 bits of 0x90: alive +0, matrix +0x10, speed
    // +0x50, size +0x60, cell +0x64, spins +0x70), another 30, and the weather's wind 0x10.
    const BALL: usize = 8;
    const MT: usize = BALL + 0x290;
    const RAND: usize = MT + 0x9c8;
    const CONTACTS: usize = RAND + 8;
    const POOL: usize = CONTACTS + 0xf0 + 0x80;
    const WIND: usize = POOL + 60 * 0x90;
    const SIZE: usize = WIND + 0x10;
    let (table, dive) = (game.bounce_debris(), game.foot().debris);
    let materials = hst_sim::court::materials(game);
    let court = u(data, 0) as usize;
    let fc = &game.foot().courts[court];
    let mut ground = DebrisCourt { grass: fc.grass, clay: fc.clay, court };
    if kind == 0 {
        // the recording forced the court's clay flag on and its grass flag off
        (ground.grass, ground.clay) = (false, true);
    }
    let frames: Vec<&[u8]> = data[4..].as_chunks::<SIZE>().0.iter().map(|s| s.as_slice()).collect();
    let rand_at = |b: &[u8]| hst_sim::rng::Rand(u64::from_le_bytes(b[RAND..RAND + 8].try_into().unwrap()));
    let steps = |mut a: hst_sim::rng::Rand, b: hst_sim::rng::Rand| (0..2000).find(|_| a.0 == b.0 || (a.next(), false).1);
    let mt = |b: &[u8]| Mt::from_ram(&b[MT..]);
    // the visible replay's first bounce: the ball's first, on a frame that draws only a few hundred rand()s (the
    // fast-forward before it draws ~500 a frame and throws too)
    let bounces = |b: &[u8]| u(b, BALL + 0x224);
    let at = (2..frames.len())
        .rfind(|&i| {
            let (a, b) = (mt(frames[i - 1]), mt(frames[i]));
            bounces(frames[i - 1]) == 0 &&
                bounces(frames[i]) == 1 &&
                (a.0.0, a.0.1) != (b.0.0, b.0.1) &&
                steps(rand_at(frames[i - 1]), rand_at(frames[i])).is_some_and(|n| n < 200)
        })
        .expect("a replay throw in the recording");
    let mut bits = BounceBits::default();
    let mut checked = 0;
    for i in at - 1..frames.len() {
        let (prev, b) = (frames[i - 1], frames[i]);
        let v = u(b, 0);
        if v != u(prev, 0) + 1 {
            break; // a frame the recorder missed
        }
        let ball = &b[BALL..];
        let c = &b[CONTACTS..];
        let first = (c[..0xf0].iter().any(|&x| x != 0)).then(|| Contact {
            point: v4(c, 0x10),
            vel: v4(c, 0x20),
            normal: v4(c, 0x30),
            court: materials[c[0x40] as usize].court,
        });
        let pos = v4(ball, 0xe0);
        // the lens flare draws 24 rand()s first each game tick: none on a vsync the game skips, 48 on one it catches
        // up; anything else is the replay ending
        let flares = steps(rand_at(prev), rand_at(b)).unwrap_or(1);
        let ticks = if i == at { 1 } else { flares / 24 };
        if i > at && flares % 24 != 0 {
            break;
        }
        let mut g = mt(prev);
        let mut draws = 0;
        let mut crand = rand_at(prev);
        for _ in 0..ticks {
            (0..24).for_each(|_| _ = crand.next());
            bits.replay = hst_sim::effect::Replayed { on: true, far: false, wet: false, wind: v4(b, WIND), crand };
            bits.tick(&table, &dive, ground, u(ball, 0x224) as i32, first.as_ref(), [pos[0], pos[1], pos[2]], false, false, &mut || {
                draws += 1;
                g.next()
            });
            crand = bits.replay.crand;
        }
        if i < at {
            assert_eq!(draws, 0, "vsync {v}");
            continue;
        }
        if i == at {
            // the throw is all either generator draws that frame (other frames, a stroke's sound can draw too)
            let want = mt(b);
            assert_eq!((g.0.0, g.0.1), (want.0.0, want.0.1), "sound generator after the throw, vsync {v} ({draws} draws)");
            assert_eq!(bits.replay.crand.0, rand_at(b).0, "rand() after the throw, vsync {v}");
        } else {
            assert_eq!(draws, 0, "vsync {v}");
            assert_eq!(crand.0, rand_at(b).0, "rand() after the frame's flares, vsync {v}");
        }
        assert_eq!(bits.kind, kind);
        for (k, s) in bits.bits.iter().enumerate() {
            let e = &b[POOL + k * 0x90..];
            assert_eq!(s.alive, e[0] != 0, "bit {k} alive, vsync {v}");
            let got = s.m.concat().into_iter().chain(s.vel).chain([s.size]).map(f32::to_bits).collect::<Vec<_>>();
            let want = (0..16).map(|j| f(e, 0x10 + 4 * j)).chain(v4(e, 0x50)).chain([f(e, 0x60)]).map(f32::to_bits).collect::<Vec<_>>();
            assert_eq!(got, want, "bit {k} matrix, speed, size, vsync {v}");
            assert_eq!(s.cell, [u(e, 0x64) as i32, u(e, 0x68) as i32], "bit {k} cell, vsync {v}");
            // a clod doesn't spin: only a blade has spins
            if kind == 1 {
                assert_eq!(s.spin.map(f32::to_bits), v4(e, 0x70).map(f32::to_bits), "blade {k} spins, vsync {v}");
            }
        }
        checked += 1;
    }
    assert!(checked > 60, "{checked} frames checked");
}

/// B991: the same replay with the court's clay flag forced on (`research/b991_replay_debris.py … dirt`,
/// `fixtures/b991/replay_clay.bin`): the first bounce throws the game's 30 clods, which fly, fall and shrink as the
/// game's do, bit for bit.
#[test]
fn a_replay_bounce_throws_the_games_clay_clods() {
    replay_bounce("replay_clay.bin", 0);
}

/// B1130: a smash landing on the European disc (50 Hz), recorded on court 6 from the B1126 smash state
/// (`BOUNCE_CLODS=1 BOUNCE_RAIN=3 BOUNCE_LOBS=1,3 tools/record_bounce.py 8 300`, `fixtures/b1130/wet_clods_eu.bin`; with
/// `BOUNCE_DRY=72950` the court dries before the landing, `dry_clods_eu.bin`). The game's crater flag says which bounce
/// is the smash. The port throws the game's 30 clods with the same 120 draws of the sound manager's generator, and
/// every clod's alive flag, position, speed, size and cell match the game's bit for bit, frame by frame, until all
/// have landed: the European program steps them whole frames, as at 60 Hz.
#[test]
fn a_european_smash_landing_throws_the_games_clods() {
    for name in ["wet_clods_eu.bin", "dry_clods_eu.bin"] {
        european_smash(name);
    }
}

/// [`a_european_smash_landing_throws_the_games_clods`] on recording `fixtures/b1130/<name>`.
fn european_smash(name: &str) {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let Some(disc) = fixture::discs().into_iter().find(|d| d.release == exe::Release::Europe) else {
        return fixture::skip(format_args!("no European disc, {name} skipped"));
    };
    let Ok(data) = fixture::read(format!("{root}/fixtures/b1130/{name}")) else {
        return fixture::skip(format_args!("b1130/{name} absent, skipped"));
    };
    let mut iso = disc.iso();
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
    let game = exe::Game::new(&cnf, &bin).unwrap();
    // Header: court, then each of the three models' MOR and MTA entry counts. Per frame: vsync 4 + 4 pad, the bounce
    // object 0xfc0 (crater live +0xe6c), effects 0x100, ball 0x290, first contact records 0xf0, the three models
    // (0x140 each with their entries), the sound generator 0x9c8, then the debris object's four pools of 0x1100
    // (30 bits of 0x90, then the next pool's 0x20 head): the third holds the smash clods.
    let head: Vec<usize> = (0..7).map(|k| u(&data, 4 * k) as usize).collect();
    const BOUNCE: usize = 8;
    const BALL: usize = BOUNCE + 0xfc0 + 0x100;
    const CONTACTS: usize = BALL + 0x290;
    let mt_at = CONTACTS + 0xf0 + (0..3).map(|m| 0x140 + head[1 + 2 * m] * 0x28 + head[2 + 2 * m] * 0x20).sum::<usize>();
    let clods = mt_at + 0x9c8 + 2 * 0x1100;
    let size = mt_at + 0x9c8 + 4 * 0x1100;
    let (table, foot) = (game.bounce_debris(), game.foot());
    let dive = foot.debris;
    let materials = hst_sim::court::materials(&game);
    let court = head[0];
    let fc = &foot.courts[court];
    let ground = DebrisCourt { grass: fc.grass, clay: fc.clay, court };
    let frames: Vec<&[u8]> = data[28..].chunks_exact(size).collect();
    let mt = |b: &[u8]| Mt::from_ram(&b[mt_at..]);
    let mut bits = BounceBits::default().for_build(hst_sim::build::Build::Europe);
    let (mut thrown, mut live_frames) = (0, 0);
    for w in frames.windows(2) {
        let (prev, b) = (w[0], w[1]);
        let v = u(b, 0);
        if v != u(prev, 0) + 1 {
            // a frame the recorder skipped: only allowed while no clod flies
            assert!(!bits.smash_live, "{name}: frames skipped before vsync {v} with clods in the air");
            continue;
        }
        let ball = &b[BALL..];
        let c = &b[CONTACTS..CONTACTS + 0xf0];
        let first = (c.iter().any(|&x| x != 0)).then(|| Contact {
            point: v4(c, 0x10),
            vel: v4(c, 0x20),
            normal: v4(c, 0x30),
            court: materials[c[0x40] as usize].court,
        });
        let pos = v4(ball, 0xe0);
        let smash = b[BOUNCE + 0xe6c] != 0;
        let mut g = mt(prev);
        let mut draws = 0;
        bits.tick(&table, &dive, ground, u(ball, 0x224) as i32, first.as_ref(), [pos[0], pos[1], pos[2]], false, smash, &mut || {
            draws += 1;
            g.next()
        });
        if draws > 0 {
            thrown += 1;
            assert_eq!(draws, 120, "{name}: vsync {v}");
            let want = mt(b);
            assert_eq!((g.0.0, g.0.1), (want.0.0, want.0.1), "{name}: generator after the throw, vsync {v}");
        }
        let pool = &b[clods..];
        for (k, s) in bits.smash.iter().enumerate() {
            let e = &pool[k * 0x90..];
            assert_eq!(s.alive, e[0] != 0, "{name}: clod {k} alive, vsync {v}");
            if thrown == 0 {
                continue;
            }
            let got = [s.m[3], s.vel].concat().into_iter().chain([s.size]).map(f32::to_bits).collect::<Vec<_>>();
            let want = [v4(e, 0x40), v4(e, 0x50)].concat().into_iter().chain([f(e, 0x60)]).map(f32::to_bits).collect::<Vec<_>>();
            assert_eq!(got, want, "{name}: clod {k} position, speed, size, vsync {v}");
            assert_eq!(s.cell, [u(e, 0x64) as i32, u(e, 0x68) as i32], "{name}: clod {k} cell, vsync {v}");
        }
        live_frames += bits.smash_live as usize;
    }
    assert_eq!(thrown, 1, "{name}");
    assert!(live_frames >= 20 && !bits.smash_live, "{name}: {live_frames} frames with clods in the air");
}
