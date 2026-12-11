//! A player's dive debris on the European disc (SCES-54535, 50 Hz) against its own instant replays (B1131): the
//! clods and grass blades a replayed dive throws match the game bit for bit, frame for frame.
//!
//! Recordings, git-ignored, in `fixtures/b1131/` (`tools/record_foot.py 8 <n> <out> extras` from the European bot
//! match state `fixtures/m169/eu-bot-late.p2s`, court 6, an instant replay forced after every point):
//! `dive_clods_eu.bin` (`FOOT_DEBRIS=dirt FOOT_FROM=78420`, 80 frames, one dive), `dive_clods2_eu.bin` (`83450`, 200
//! frames, three dives, two groups up at once), `dive_clods3_eu.bin` (`76820`, 40), `dive_clods4_eu.bin` (`82300`,
//! 45), and on the grass court as it is `dive_blades_eu.bin` (`FOOT_DEBRIS=grass FOOT_FROM=73870`, 40, one dive) and
//! `dive_blades2_eu.bin` (`80670`, 70, two dives). Each frame is laid out as `foot_s05g.bin` (tests/foot.rs). Blades
//! fall by their row's sink, not gravity: they play the same on either build.

use hst_data::{exe, fixture};
use hst_sim::build::Build;
use hst_sim::foot::{BITS, Bit, Feet, Runner};
use hst_sim::ps2::F;

fn f(b: &[u8], o: usize) -> f32 {
    f32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn i(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn v4(b: &[u8], o: usize) -> [f32; 4] {
    std::array::from_fn(|k| f(b, o + 4 * k))
}
fn m4(b: &[u8], o: usize) -> [[f32; 4]; 4] {
    std::array::from_fn(|r| v4(b, o + 16 * r))
}
fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

// Per frame: vsync 4, manager 0x40, run object 0x130, puffs 0x1000, prints 0xc80, print count 8, flags 0x10,
// tornado 0x100, ball 0x290, weather 0x10 + wind 0x10; per player (4) matrix 0x40, +0x3fa4 8, +0x3db0 8, motion
// object 0xa0, toe bones 0x80; the sound generator 0x9c8, the run object's dash block 0x1f0, per player 0x20 + three
// bone matrices 0xc0; the debris slots 0x2d00, the C `rand()` state 8, per player the head node's matrix 0x40.
const RUN: usize = 0x44;
const FLAGS: usize = RUN + 0x130 + 0x1000 + 0xc80 + 8;
const WIND: usize = FLAGS + 0x10 + 0x100 + 0x290 + 0x10;
const PL: usize = WIND + 0x10;
const PLSZ: usize = 0x40 + 8 + 8 + 0xa0 + 0x80;
const MT: usize = PL + 4 * PLSZ;
const DASH: usize = MT + 0x9c8;
const EX: usize = DASH + 0x1f0;
const EXSZ: usize = 0x20 + 0xc0;
const DB: usize = EX + 4 * EXSZ;
const ANCHOR: usize = DB + 0x2d00 + 8;
const FRAME: usize = ANCHOR + 0x100;

fn mt(fr: &[u8]) -> hst_sim::weather::Mt {
    hst_sim::weather::Mt::from_words(std::array::from_fn(|k| i(fr, MT + 4 + 4 * k) as u32), i(fr, MT + 0x9c4) as usize)
}

/// The recorded debris state: the step state the throw reads, the streaks, bursts, groups and their bits.
fn state(fr: &[u8], build: Build) -> Feet {
    let h = &fr[RUN..];
    let mut feet = Feet {
        armed: std::array::from_fn(|p| std::array::from_fn(|f| h[0xd4 + 2 * p + f] != 0)),
        cooldown: std::array::from_fn(|p| std::array::from_fn(|f| i(h, 0xfc + 8 * p + 4 * f))),
        after_point: h[0xc0] != 0,
        dash: std::array::from_fn(|p| (fr[DASH + 0x50 + 0x50 * p] != 0).then(|| m4(fr, DASH + 0x10 + 0x50 * p))),
        burst: std::array::from_fn(|p| fr[DASH + 0x1dd + p] != 0),
        replay: true,
        groups: i(fr, DASH) as usize,
        kinds: std::array::from_fn(|k| i(fr, DASH + 4 + 4 * k)),
        crand: hst_sim::weather::Rand(u64::from_le_bytes(fr[DB + 0x2d00..DB + 0x2d08].try_into().unwrap())),
        ..Feet::default()
    }
    .for_build(build);
    feet.bits = std::array::from_fn(|g| {
        std::array::from_fn(|s| {
            let o = DB + 0x90 * (20 * g + s);
            Bit { alive: fr[o] != 0, m: m4(fr, o + 0x10), vel: v4(fr, o + 0x50), size: f(fr, o + 0x60), cell: [i(fr, o + 0x64), i(fr, o + 0x68)], spin: v4(fr, o + 0x70), rgb: [f(fr, o + 0x80), f(fr, o + 0x84), f(fr, o + 0x88)] }
        })
    });
    feet
}

/// The live fields of every bit alive in `want` (by its group's kind), and every alive flag, in `want`'s groups. The
/// slots past the group count are left out: in slow motion the game keeps the last tick's groups there, two groups up
/// (`us_dive_17010.bin`), but nothing ages, counts or draws them, and a throw rewrites a slot whole.
fn debris_key(a: &Feet, want: &Feet) -> (usize, [i32; 3], Vec<Vec<u32>>) {
    let mut v = vec![];
    for g in 0..want.groups.min(3) {
        for (s, w) in a.bits[g].iter().zip(&want.bits[g]) {
            v.push(vec![s.alive as u32]);
            if w.alive {
                v.push(bits(&[s.m[3].as_slice(), &s.vel, &[s.size, f32::from_bits(s.cell[0] as u32), f32::from_bits(s.cell[1] as u32)]].concat()));
                if want.kinds[g] == 1 {
                    v.push(bits(&[s.m[..3].concat().as_slice(), &s.spin, &s.rgb].concat()));
                }
            }
        }
    }
    (a.groups, [a.kinds[0], a.kinds[1], a.kinds[2]], v)
}

fn runners(fr: &[u8]) -> Vec<Runner> {
    let h = &fr[RUN..];
    (0..4)
        .map(|p| {
            let (b, x) = (&fr[PL + PLSZ * p..], &fr[EX + EXSZ * p..]);
            Runner {
                character: i(h, 0x7c + 4 * p) as usize,
                motion: i(b, 0x50 + 0x20),
                sub: i(b, 0x48),
                toes: [v4(b, 0xf0 + 0x30), v4(b, 0x130 + 0x30)],
                m: m4(b, 0),
                slide: b[0x41] != 0,
                pelvis: m4(x, 0x20),
                spine: m4(x, 0x60),
                head: v4(fr, ANCHOR + 0x40 * p + 0x30),
                dive: fr[4 + 0x18 + p] != 0 && fr[4 + 0x21 + 8 * p] == 3,
                lunge: f(x, 0),
                dive_over: x[0x10 + 9] != 0,
                no_steps: false,
            }
        })
        .collect()
}

/// Every frame of `fixtures/b1131/<name>` on the European tuning `t`, played by `build`: the debris after the port's
/// tick matches the game's (the dive's sound-generator draws found by skipping up to 400 words other callers took
/// first; a frame the game didn't update is let through; slow-motion frames between ticks: `slow_motion`). Returns the
/// dives thrown, the bit-frames checked at ticks and between them.
fn replay(t: &exe::Foot, name: &str, kind: usize, build: Build, data: &[u8]) -> Result<(usize, usize, usize), String> {
    let mut t = t.clone();
    let court = i(data, 0) as usize;
    // the dirt recordings turn the court's grass off and clay on
    (t.courts[court].grass, t.courts[court].clay) = (kind == 1, kind == 0);
    assert_eq!((data.len() - 8) % FRAME, 0, "{name}: not whole frames");
    let frames: Vec<&[u8]> = data[8..].as_chunks::<FRAME>().0.iter().map(|s| s.as_slice()).collect();
    let (mut thrown, mut alive, mut blended) = (0, 0, 0);
    // the last frame shown at a whole tick, and the slow-motion frames shown since, between it and the next
    let (mut whole, mut slowed) = (0, vec![]);
    for k in 1..frames.len() {
        let (fr, prev) = (frames[k], frames[k - 1]);
        assert_eq!(i(fr, 0), i(prev, 0) + 1, "{name} frame {k}: gap");
        let mut feet = state(prev, build);
        let held = state(frames[whole], build);
        (feet.bits, feet.groups) = (held.bits, held.groups);
        let want = state(fr, build);
        let runners = runners(fr);
        let wkey = debris_key(&want, &want);
        let diving = runners.iter().any(|r| r.dive);
        // other `rand()` callers draw first in the frame: a blade group's 60 draws end at the recorded state
        let mut r = feet.crand;
        let n = (0..5000usize).find(|_| r.0 == want.crand.0 || r.next() == u32::MAX).unwrap_or(0);
        for _ in 0..n.saturating_sub(60) {
            feet.crand.next();
        }
        let tick = |skip: usize| {
            let mut g = mt(prev);
            (0..skip).for_each(|_| {
                g.next();
            });
            let mut one = feet.clone();
            one.tick(&t, court, fr[FLAGS] != 0, fr[FLAGS + 1] != 0, v4(fr, WIND), &runners, fr[RUN + 0x120] != 0, &mut || g.next());
            one
        };
        let before = feet.groups;
        if let Some(one) = (0..if diving { 400 } else { 1 }).map(tick).find(|one| debris_key(one, &want) == wkey) {
            thrown += (one.groups > before || one.kinds != feet.kinds) as usize;
            alive += one.bits.iter().flatten().filter(|s| s.alive).count();
            blended += slow_motion(name, &held, &want, whole, &slowed, &frames, build)?;
            (whole, slowed) = (k, vec![]);
            continue;
        }
        if debris_key(&feet, &want) == wkey {
            (whole, slowed) = (k, vec![]);
            continue;
        }
        // a slow-motion replay frame between ticks: the game keeps the last tick's groups two groups up
        let kept = |g: usize| DB + 0x90 * BITS * g..DB + 0x90 * BITS * (g + 1);
        if (1..=2).contains(&held.groups) && (0..held.groups).all(|g| fr[kept(g + 2)] == frames[whole][kept(g)]) {
            slowed.push(k);
            continue;
        }
        let (got, w) = (debris_key(&tick(0), &want), wkey);
        let mut msg = format!("{name} frame {k} (vsync {}): debris differs; groups {} {:?} vs {} {:?}", i(fr, 0), got.0, got.1, w.0, w.1);
        for (n, (a, b)) in got.2.iter().zip(&w.2).enumerate().filter(|(_, (a, b))| a != b).take(4) {
            let fl = |v: &Vec<u32>| v.iter().map(|&b| f32::from_bits(b)).collect::<Vec<_>>();
            msg += &format!("\n{n}: got  {:?}\n{n}: want {:?}", fl(a), fl(b));
        }
        return Err(msg);
    }
    Ok((thrown, alive, blended))
}

/// The slow-motion frames `slowed` between the ticks shown at frame `whole` (`held`) and the next (`next`) show the
/// debris that share of the way between them (`Feet::between`): the same bits alive, each within a few ulps of a metre
/// from the port's position and size (the draws only have to look right). Returns the bit-frames checked.
fn slow_motion(name: &str, held: &Feet, next: &Feet, whole: usize, slowed: &[usize], frames: &[&[u8]], build: Build) -> Result<usize, String> {
    let n = slowed.len() as u32 + 1;
    let near = |a: f32, b: f32| (F(a) - b).0.abs() <= 2e-6;
    let mut checked = 0;
    for (j, &k) in (1..).zip(slowed) {
        let (got, want) = (held.between(next, (F(j as f32) / n as f32).0), state(frames[k], build));
        for (g, (got, want)) in got.iter().zip(&want.bits).enumerate().take(held.groups) {
            for (s, (a, b)) in got.iter().zip(want).enumerate() {
                let close = a.m[3][..3].iter().zip(&b.m[3][..3]).all(|(&x, &y)| near(x, y)) && near(a.size, b.size);
                if a.alive != b.alive || b.alive && !close {
                    return Err(format!("{name} frame {k} ({j}/{n} after frame {whole}): group {g} bit {s}: got {} {:?} {}, want {} {:?} {}", a.alive, a.m[3], a.size, b.alive, b.m[3], b.size));
                }
                checked += b.alive as usize;
            }
        }
    }
    Ok(checked)
}

#[test]
fn a_european_dive_throws_the_games_debris() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let Some(disc) = fixture::discs().into_iter().find(|d| d.release == exe::Release::Europe) else {
        return fixture::skip(format_args!("no European disc, skipped"));
    };
    let mut iso = disc.iso();
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
    let t = exe::Game::new(&cnf, &bin).unwrap().foot();
    for (name, kind) in [("dive_clods_eu.bin", 0), ("dive_clods2_eu.bin", 0), ("dive_clods3_eu.bin", 0), ("dive_clods4_eu.bin", 0), ("dive_blades_eu.bin", 1), ("dive_blades2_eu.bin", 1)] {
        let Ok(data) = fixture::read(format!("{root}/fixtures/b1131/{name}")) else {
            fixture::skip(format_args!("b1131/{name} absent, skipped"));
            continue;
        };
        let (thrown, alive, _) = replay(&t, name, kind, Build::Europe, &data).unwrap_or_else(|e| panic!("{e}"));
        eprintln!("{name}: {thrown} throws, {alive} bit-frames");
        assert!(thrown > 0 && alive > 100, "{name}: no debris");
        // the clods' fall is what 50 Hz changes: played at 60 Hz they leave the game's path
        if kind == 0 {
            assert!(replay(&t, name, kind, Build::Us, &data).is_err(), "{name}: the 60 Hz fall matches too");
        }
    }
}

/// The same check on the US disc (`fixtures/b1131/us_dive_<from>.bin`: `FOOT_DEBRIS=dirt FOOT_FROM=<from>
/// record_foot.py 5 <n> … extras` from the US bot match, six replayed dives; `17010`'s two play in the replay's slow
/// motion, the frames between its ticks showing the debris part of the way to the next, B1132): the dive throw's
/// share of the dive length is the same single-precision 0.3 on both builds.
#[test]
fn a_us_dive_throws_the_games_clods() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let Some(disc) = fixture::discs().into_iter().find(|d| d.release == exe::Release::Us) else {
        return fixture::skip(format_args!("no US disc, skipped"));
    };
    let mut iso = disc.iso();
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
    let t = exe::Game::new(&cnf, &bin).unwrap().foot();
    for from in [14150, 15230, 17010, 18380, 19560] {
        let name = format!("us_dive_{from}.bin");
        let Ok(data) = fixture::read(format!("{root}/fixtures/b1131/{name}")) else {
            fixture::skip(format_args!("b1131/{name} absent, skipped"));
            continue;
        };
        let (thrown, alive, blended) = replay(&t, &name, 0, Build::Us, &data).unwrap_or_else(|e| panic!("{e}"));
        eprintln!("{name}: {thrown} throws, {alive} bit-frames, {blended} in slow motion");
        assert!(from != 17010 || blended > 1000, "{name}: no slow-motion frames checked");
        assert!(thrown > 0 && alive > 100, "{name}: no debris");
    }
}
