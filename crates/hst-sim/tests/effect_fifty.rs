//! The European disc's effects at 50 Hz against its own bot match (`fixtures/b1117/`, `tools/record_sparks.py`,
//! `record_flight.py`, `record_trails.py`, `record_bounce.py` and `record_marker.py` 8 from
//! `fixtures/m169/eu-bot-late.p2s`): the hit sparks, the flight ribbon and glow, the swing trails, the bounce marks,
//! puffs and ring and the red landing marker play as the European program plays them, bit for bit, every frame. The
//! recorders keep only frames read between two game updates (`tools/quiet.py`), so a recording skips some: an effect
//! the game started in a skipped frame, or that a skipped frame cut into, is waited out, and the port picks up again
//! from the game's own state once it has ended.

use hst_data::exe::Release;
use hst_data::fixture;
use hst_data::{ani, exe, mdl, mor, mtl, xb::Archive};
use hst_sim::build::Build;
use hst_sim::effect::{Bounce, Contact, Effect, FLIGHT_COLOURS, Flight, Glow, Mark, Roll, SPARKS, Spark, Sparks, Trail};

fn f(b: &[u8], o: usize) -> f32 {
    f32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn i(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn v4(b: &[u8], o: usize) -> [f32; 4] {
    std::array::from_fn(|k| f(b, o + 4 * k))
}
fn bits<const N: usize>(v: [f32; N]) -> [u32; N] {
    v.map(f32::to_bits)
}

/// The European recording `name` (`fixtures/b1117/`), or None (skipped) without it or the European disc.
fn recording(name: &str) -> Option<(Vec<u8>, fixture::Disc)> {
    recording_in("b1117", name)
}

/// The European recording `fixtures/<task>/<name>`, or None (skipped) without it or the European disc.
fn recording_in(task: &str, name: &str) -> Option<(Vec<u8>, fixture::Disc)> {
    let dir = std::env::var("HST_FIXTURES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures").into());
    let Some(disc) = fixture::discs().into_iter().find(|d| d.release == Release::Europe) else {
        fixture::skip(format_args!("no European disc, {name} skipped"));
        return None;
    };
    match fixture::read(format!("{dir}/{task}/{name}")) {
        Ok(data) => Some((data, disc)),
        Err(_) => {
            fixture::skip(format_args!("{task}/{name} absent, skipped"));
            None
        }
    }
}

/// Frames since the previous sample (1 unless the recorder skipped some).
fn gaps(frames: &[&[u8]]) -> Vec<u32> {
    (0..frames.len()).map(|n| if n == 0 { 1 } else { i(frames[n], 0) as u32 - i(frames[n - 1], 0) as u32 }).collect()
}

// sparks: vsync, effects 0x100, sparks 0x70, sparks 25×0x40, rolls 25×0x50, ball 0x290, court marker 0x40
mod sp {
    pub const FX: usize = 4;
    pub const SP: usize = 0x104;
    pub const PARTS: usize = 0x174;
    pub const ROLLS: usize = 0x7b4;
    pub const BALL: usize = 0xf84;
    pub const MARK: usize = 0x1214;
    pub const SIZE: usize = MARK + 0x40;
}

fn rolls(s: &[u8]) -> [Roll; SPARKS] {
    std::array::from_fn(|k| {
        let r = &s[sp::ROLLS + 0x50 * k..];
        Roll { turn: std::array::from_fn(|j| v4(r, 0x10 * j)), u: [f(r, 0x40), f(r, 0x44), f(r, 0x48)] }
    })
}
fn spark(s: &[u8], k: usize) -> (bool, Spark) {
    let p = &s[sp::PARTS + 0x40 * k..];
    (i(p, 0) != 0, Spark { pos: v4(p, 0x10), vel: v4(p, 0x20), size: f(p, 0x30), life: i(p, 0x34) })
}

/// Every burst's sparks: their speeds, sizes and lives as thrown, and every frame after, as at 60 Hz (the European
/// program left the sparks' per-frame steps and lives alone: a burst lasts 20 % longer there).
#[test]
fn sparks_fifty() {
    let Some((data, _)) = recording("sparks_eu.bin") else { return };
    let frames: Vec<&[u8]> = data.as_chunks::<{ sp::SIZE }>().0.iter().map(|s| s.as_slice()).collect();
    let gap = gaps(&frames);
    let mut port = Sparks::new(rolls(frames[0]));
    let (mut bursts, mut checked, mut waited) = (0, 0, false);
    for n in 1..frames.len() {
        let (was, s) = (frames[n - 1], frames[n]);
        let any = |s: &[u8]| (0..SPARKS).any(|k| spark(s, k).0);
        // a skipped frame inside a burst: wait it out, then carry on from the game's sparks (all gone)
        if gap[n] != 1 || waited {
            waited = any(s);
            port = Sparks::new(rolls(s));
            continue;
        }
        let ((a0, p0), (a1, p1)) = (spark(was, 0), spark(s, 0));
        if a1 && (!a0 || p1.life != p0.life - 1) {
            port.rolls = rolls(s);
            port.start(i(s, sp::FX + 0xd0), i(s, sp::SP + 0x54) == i(s, sp::FX + 0x7c), v4(s, sp::MARK + 0x30), v4(s, sp::BALL + 0x140));
            bursts += 1;
        }
        port.tick(&mut hst_sim::rng::Mt::new(1));
        port.rolls = rolls(s);
        for k in 0..SPARKS {
            let (active, want) = spark(s, k);
            let got = &port.sparks[k];
            assert_eq!(got.life > 0, active, "frame {n} spark {k} active");
            if active {
                assert_eq!((bits(got.pos), bits(got.vel), got.size.to_bits(), got.life), (bits(want.pos), bits(want.vel), want.size.to_bits(), want.life), "frame {n} spark {k}");
                checked += 1;
            }
        }
    }
    eprintln!("{bursts} bursts, {checked} spark frames");
    assert!(bursts >= 15 && checked >= 3000);
}

// flight: vsync 8, effects 0x100, flight 0xb0, its 50 samples 0x10, glow 0x70, ball 0x290, court marker 0x40
mod fl {
    pub const FX: usize = 8;
    pub const FL: usize = FX + 0x100;
    pub const PTS: usize = FL + 0xb0;
    pub const GLOW: usize = PTS + 0x320;
    pub const BALL: usize = GLOW + 0x70;
    pub const MARK: usize = BALL + 0x290;
    pub const SIZE: usize = MARK + 0x40;
}

/// The flight ribbon's samples from each hit, and the glow's 30 frames, as at 60 Hz: the European program samples
/// the ball every frame and counts the glow in frames (so it glows 0.6 s, not 0.5 s).
#[test]
fn flight_fifty() {
    use fl::*;
    let Some((data, _)) = recording("flight_eu.bin") else { return };
    let frames: Vec<&[u8]> = data.as_chunks::<SIZE>().0.iter().map(|s| s.as_slice()).collect();
    let gap = gaps(&frames);
    let (mut ribbon, mut glow) = (Flight::default(), Glow::default());
    let (mut starts, mut glows, mut checked, mut glowed) = (0, 0, 0, 0);
    // a skipped frame cuts the ribbon until the next hit restarts it, and the glow until it ends
    let (mut ribbon_cut, mut glow_cut) = (true, true);
    for n in 1..frames.len() {
        let (was, s) = (frames[n - 1], frames[n]);
        let live = s[FL + 0x70] != 0;
        let colour = u32::from_le_bytes(std::array::from_fn(|k| f(s, FL + 0x90 + 4 * (3 - k)) as u8));
        let glow_life = if i(s, GLOW + 0x50) == 1 { i(s, GLOW + 0x60) } else { 0 };
        if gap[n] != 1 {
            (ribbon_cut, glow_cut) = (true, true);
            continue;
        }
        if live && i(s, FL + 0x74) == 1 && (was[FL + 0x70] == 0 || i(was, FL + 0x74) != 1) {
            ribbon.start(i(s, FX + 0xd0), colour == FLIGHT_COLOURS[5]);
            ribbon_cut = false;
            starts += 1;
        }
        if !live {
            ribbon.live = false;
            ribbon_cut = false;
        }
        if glow_life == 29 && i(was, GLOW + 0x60) != 29 {
            glow.start(i(s, FX + 0xd0));
            glow_cut = false;
            glows += 1;
        }
        ribbon.tick(v4(s, MARK + 0x30), v4(s, BALL + 0x140));
        glow.tick();
        if glow_cut {
            glow_cut = glow_life != 0;
            glow = Glow::default();
        } else {
            assert_eq!(glow.life, glow_life, "frame {n} glow");
            glowed += (glow_life > 0) as i32;
        }
        if ribbon_cut {
            continue;
        }
        assert_eq!(ribbon.live, live, "frame {n} live");
        if !live {
            continue;
        }
        assert_eq!(ribbon.colour, colour, "frame {n} colour");
        assert_eq!((ribbon.count, ribbon.tail, ribbon.head), (i(s, FL + 0x74) as usize, i(s, FL + 0x78) as usize, i(s, FL + 0x7c) as usize), "frame {n} ring");
        for k in 0..ribbon.count {
            let j = (ribbon.tail + k) % ribbon.points.len();
            assert_eq!(bits(ribbon.points[j]), bits(v4(s, PTS + 0x10 * j)), "frame {n} sample {j}");
        }
        assert_eq!(ribbon.speed.to_bits(), f(s, FL + 0xa4).to_bits(), "frame {n} speed");
        checked += 1;
    }
    eprintln!("{starts} ribbons, {glows} glows ({glowed} frames), {checked} ribbon frames");
    assert!(starts >= 20 && glows >= 15 && checked >= 1000);
}

// trails: vsync, clock 8, effects 0x100, per player: trail 0xa8, 48 samples 0x30, motion state 0x90, racket 0x40
const PLAYER: usize = 0xa8 + 48 * 0x30 + 0x90 + 0x40;
const TRAILS: usize = 0x10c + 4 * PLAYER;

/// Each swing's trail: its length in frames as the game set it (a swing keeps its frame count at 50 Hz), then every
/// frame's samples, reach, width, alpha and end.
#[test]
fn trails_fifty() {
    let Some((data, _)) = recording("trails_eu.bin") else { return };
    let frames: Vec<&[u8]> = data.as_chunks::<TRAILS>().0.iter().map(|s| s.as_slice()).collect();
    let gap = gaps(&frames);
    let mut trails = vec![Trail::default(); 4];
    // a skipped frame cuts a player's trail until their next swing
    let mut cut = [true; 4];
    let (mut starts, mut drawn) = (0, 0);
    for n in 1..frames.len() {
        for (k, tr) in trails.iter_mut().enumerate() {
            let at = 0x10c + k * PLAYER;
            let (was, s) = (&frames[n - 1][at..], &frames[n][at..]);
            let (t, pts, mot, mat) = (&s[..0xa8], &s[0xa8..], &s[0x9a8..], &s[0xa38..]);
            let live = i(t, 0x50) == 1;
            if gap[n] != 1 {
                cut[k] = true;
                continue;
            }
            if live && (i(was, 0x50) != 1 || i(t, 0x70) != i(was, 0x70) || i(t, 0x6c) > i(was, 0x6c)) {
                tr.start(i(t, 0x74), i(t, 0x70));
                cut[k] = false;
                starts += 1;
            }
            let racket: [[f32; 4]; 4] = std::array::from_fn(|r| std::array::from_fn(|c| f(mat, 0x10 * r + 4 * c)));
            tr.tick(i(mot, 0x20), &racket);
            if cut[k] {
                continue;
            }
            assert_eq!(tr.live, live, "frame {n} player {k} live");
            if !live {
                continue;
            }
            assert_eq!((tr.life, tr.count), (i(t, 0x6c), i(t, 0x84) as usize), "frame {n} player {k} life, count");
            for (j, p) in tr.points.iter().enumerate().take(48) {
                let want: Vec<u32> = (0..8).map(|c| f(pts, 0x30 * j + 4 * c).to_bits()).collect();
                assert_eq!(p.as_flattened().iter().map(|v| v.to_bits()).collect::<Vec<_>>(), want, "frame {n} player {k} sample {j}");
            }
            if tr.count >= 2 {
                drawn += 1;
                let want = [f(t, 0x78), f(t, 0x7c), f(t, 0x80)];
                assert_eq!(bits([tr.reach, tr.width, tr.alpha]), bits(want), "frame {n} player {k} reach, width, alpha");
            }
        }
    }
    eprintln!("{starts} swings, {drawn} drawn frames");
    assert!(starts >= 15 && drawn >= 300);
}

/// The bounce marks and dust puffs, as at 60 Hz (a puff lives 20 frames), and the ring model played at the European
/// rate (`Effect::for_build`: its keys at 96 ticks a frame, so it ends sooner).
#[test]
fn bounces_fifty() {
    let Some((data, disc)) = recording("bounce_eu.bin") else { return };
    let seen = bounce_case(&data, &disc, false);
    assert!(seen.marks >= 8 && seen.rings >= 8 && seen.craters == 0, "{seen:?}");
}

/// A smash landing on a wet court (`fixtures/b1126/wet_smash_eu.bin`: `BOUNCE_RAIN=3 BOUNCE_LOBS=1,3
/// tools/record_bounce.py 8 900` from a state saved in rain some 260 frames before a far player's smash lands, the far
/// team's strokes forced to lobs): the court's crater model plays at the European rate like the ring, its model,
/// morph and alpha keys at 96 ticks a frame, and the doubled wet puff it raises lives and rises as at 60 Hz.
#[test]
fn wet_smash_landing_fifty() {
    let Some((data, disc)) = recording_in("b1126", "wet_smash_eu.bin") else { return };
    let seen = bounce_case(&data, &disc, true);
    assert!(seen.craters >= 1 && seen.crater_frames >= 40 && seen.wet_puffs >= 1, "{seen:?}");
}

/// A dry smash landing (`fixtures/b1126/dry_smash_eu.bin`: as [`wet_smash_landing_fifty`]'s, with `BOUNCE_DRY=72950`
/// clearing the court's wet state after the smash is hit and before it lands): the crater as there, and the dust
/// cloud it raises lives, grows, fades and drifts as at 60 Hz (whole frames).
#[test]
fn dry_smash_landing_fifty() {
    let Some((data, disc)) = recording_in("b1126", "dry_smash_eu.bin") else { return };
    let seen = bounce_case(&data, &disc, true);
    assert!(seen.craters >= 1 && seen.crater_frames >= 40 && seen.dust_frames >= 10, "{seen:?}");
}

/// A wet court (`fixtures/b1126/wet_eu.bin`: `BOUNCE_RAIN=3 BOUNCE_LOBS=1,3 tools/record_bounce.py 8 20000`, the
/// match's weather schedule set to heavy rain, so it rains from the next point on): each court bounce shows the
/// `run/spray` model in the ring's place, played at the European rate, and the wet puffs rise as at 60 Hz.
#[test]
fn wet_court_fifty() {
    let Some((data, disc)) = recording_in("b1126", "wet_eu.bin") else { return };
    let seen = bounce_case(&data, &disc, true);
    assert!(seen.sprays >= 8 && seen.spray_frames >= 80 && seen.wet_puffs >= 8, "{seen:?}");
}

// the bounce object's crater matrix (side, up, forward, position), its dust cloud (a puff record: life, position
// +0x10, size +0x20, alpha +0x28) and the cloud's drift direction and speed
const CRATER_AT: usize = 0xe70;
const DUST: usize = 0xec0;
const DUST_DIR: usize = 0xf40;
const DUST_SPEED: usize = 0xf50;

/// What a bounce recording showed: marks made, rings, sprays and craters started (and the frames each was checked).
#[derive(Debug, Default)]
struct Seen {
    marks: usize,
    rings: usize,
    ring_frames: usize,
    sprays: usize,
    spray_frames: usize,
    craters: usize,
    crater_frames: usize,
    dust_frames: usize,
    wet_puffs: usize,
}

/// A model of the bounce recording's: its effect (at 60 Hz: `Bounce::for_build` retimes it) and which morph target each recorded MOR entry is.
fn bounce_model(arc: &Archive, name: &str) -> (Effect, Vec<usize>) {
    let get = |ext: &str| arc.entries.iter().find(|e| e.name.replace('\\', "/").to_ascii_lowercase().ends_with(&format!("{name}.{ext}"))).map(|e| arc.read(e).unwrap());
    let m = mdl::parse(&get("mdl").unwrap()).unwrap();
    // the spray has no skeleton animation
    let a = get("ani").map_or(ani::Anim { ticks_per_frame: 1, tracks: vec![] }, |a| ani::parse(&a).unwrap());
    let mo = mor::parse(&get("mor").unwrap(), 1).unwrap();
    let mt = mor::parse(&get("mta").unwrap(), 1).unwrap();
    let mats = mtl::parse(&get("mtl").unwrap(), get("mti").as_deref()).unwrap().materials;
    let wt: Vec<usize> = mo.tracks.iter().filter_map(|t| m.morph_names.iter().position(|n| *n == t.name)).collect();
    (Effect::new(&m, &a, &mo, &mt, &mats), wt)
}

/// One model's clocks and morph weights against its recorded block `p` (model 0x80, mesh 0x60, MOR player 0x30,
/// MTA player 0x30, MOR entries 0x28 each): the model and morph clocks, then each weight.
fn model_matches(fx: &Effect, wt: &[usize], p: &[u8], what: &str) {
    let t = fx.times();
    assert_eq!(bits([t[0], t[1], t[2]]), bits([f(p, 0x38), f(p, 0xe0 + 0x1c), f(p, 0x110 + 0x1c)]), "{what} times");
    for (j, &tg) in wt.iter().enumerate() {
        assert_eq!(fx.weights[tg].to_bits(), f(p, 0x140 + 0x28 * j + 0x24).to_bits(), "{what} weight {j}");
    }
}

/// Replays a `tools/record_bounce.py` recording of the European program through the port's `Bounce` (European
/// build) and checks every frame the recorder kept: the marks, the puffs, the ring, the spray (`spray`: recorded as a
/// third model, `BOUNCE_RAIN`), the smash crater and its dust cloud. The recorder keeps only quiet frames: after a
/// skipped one the marks carry on from the game's, and the puffs, ring, spray, crater and dust are waited out.
fn bounce_case(data: &[u8], disc: &fixture::Disc, spray: bool) -> Seen {
    let mut iso = disc.iso();
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
    let game = exe::Game::new(&cnf, &bin).unwrap();
    let materials = hst_sim::court::materials(&game);
    let arc_data = iso.read("AZUMA/C_EFF/EFFCT.XB0").unwrap();
    let arc = Archive::parse(&arc_data).unwrap();

    // header: court, per model (ring, crater[, spray]) MOR/MTA entry counts; per frame vsync 8, bounce object 0xfc0,
    // effects 0x100, ball 0x290, 3 contact records 0x50, per model {model 0x80, mesh 0x60, MOR/MTA players 0x30,
    // entries}
    let models = if spray { 3 } else { 2 };
    let court = i(data, 0) as usize;
    let counts: Vec<usize> = (0..2 * models).map(|k| i(data, 4 + 4 * k) as usize).collect();
    let msz = |k: usize| 0x140 + counts[2 * k] * 0x28 + counts[2 * k + 1] * 0x20;
    let (bo, ball, rec, m0) = (8, 8 + 0xfc0 + 0x100, 8 + 0xfc0 + 0x100 + 0x290, 8 + 0xfc0 + 0x100 + 0x290 + 0xf0);
    let (m1, m2) = (m0 + msz(0), m0 + msz(0) + msz(1));
    let size = m0 + (0..models).map(msz).sum::<usize>();
    let frames: Vec<&[u8]> = data[4 + 8 * models..].chunks_exact(size).collect();
    let gap = gaps(&frames);

    let (ring, wt) = bounce_model(&arc, "bnd/ballbound_00");
    let (crater, crater_wt) = bounce_model(&arc, &format!("smash_bnd/c{court:02}/c{court:02}_chakudan"));
    assert_eq!((wt.len(), crater_wt.len()), (counts[0], counts[2]));
    let look = game.bounce_looks()[court];
    let mut b = Bounce::new(ring, crater, look.puffs);
    let mut spray_wt = vec![];
    if spray {
        let (s, w) = bounce_model(&arc, "run/spray");
        assert_eq!(w.len(), counts[4]);
        (b, spray_wt) = (b.with_spray(s), w);
    }
    let mut b = b.for_build(Build::Europe);

    let contacts = |s: &[u8]| -> Vec<Contact> {
        let r = &s[rec..rec + 0xf0];
        if r.iter().all(|&x| x == 0) {
            return vec![];
        }
        (0..3).map(|k| Contact { point: v4(r, 0x50 * k + 0x10), vel: v4(r, 0x50 * k + 0x20), normal: v4(r, 0x50 * k + 0x30), court: materials[r[0x50 * k + 0x40] as usize].court }).collect()
    };
    let mut seen = Seen::default();
    // a skipped frame: the marks carry on from the game's; it cuts the puffs, the ring, the spray, the crater and the
    // dust until they end
    let (mut ring_cut, mut spray_cut, mut puffs_cut, mut crater_cut, mut dust_cut) = (true, true, true, true, true);
    // the game's marks: those on the court as the recording starts, and after a skipped frame (it may have stopped or
    // started their fading)
    let game_marks = |o: &[u8]| -> Vec<Mark> {
        (0..i(o, 0xd00) as usize)
            .map(|k| {
                let g = 0x80 + 0x50 * k;
                Mark { m: std::array::from_fn(|r| v4(o, g + 0x10 * r)), life: i(o, g + 0x44), len: f(o, g + 0x48), alpha: f(o, g + 0x4c) }
            })
            .collect()
    };
    for (n, s) in frames.iter().enumerate() {
        let o = &s[bo..bo + 0xfc0];
        let bounces = i(&s[ball..], 0x224);
        b.fading = o[0xd08] != 0;
        // the point's set-up: whether it rains (the game keeps it in the bounce object)
        b.set_up(o[0xd13] != 0);
        // a first bounce now is a smash landing: the game's crater shows from that frame
        let smash = o[0xe6c] != 0;
        if n == 0 || gap[n] != 1 {
            // the frames it skipped, then this one, with this frame's ball (a bounce shows in its count)
            for _ in 0..gap[n] {
                b.tick(bounces, &contacts(s), smash);
            }
            b.marks = game_marks(o);
            (ring_cut, spray_cut, puffs_cut, crater_cut, dust_cut) = (true, true, true, true, true);
        } else {
            if bounces == 1 && b.marks.len() < i(o, 0xd00) as usize {
                seen.marks += 1;
            }
            b.tick(bounces, &contacts(s), smash);
        }
        if gap[n] != 1 || n == 0 {
            continue;
        }

        assert_eq!(b.marks.len(), i(o, 0xd00) as usize, "frame {n} marks");
        for (k, m) in b.marks.iter().enumerate() {
            let g = 0x80 + 0x50 * k;
            let want: Vec<u32> = (0..16).map(|j| f(o, g + 4 * j).to_bits()).collect();
            assert_eq!(m.m.as_flattened().iter().map(|v| v.to_bits()).collect::<Vec<_>>(), want, "frame {n} mark {k} matrix");
            assert_eq!((m.life, m.len.to_bits(), m.alpha.to_bits()), (i(o, g + 0x44), f(o, g + 0x48).to_bits(), f(o, g + 0x4c).to_bits()), "frame {n} mark {k}");
        }
        // a puff (20 frames) born before the recording or in a skipped frame is waited out
        if puffs_cut && i(o, 0xe68) == 0 {
            (puffs_cut, b.puffs) = (false, vec![]);
        }
        if !puffs_cut {
            assert_eq!(b.puffs.len(), i(o, 0xe68) as usize, "frame {n} puffs");
        }
        for (k, p) in b.puffs.iter().enumerate().filter(|_| !puffs_cut) {
            let g = 0xd60 + 0x40 * k;
            assert_eq!(bits(p.pos), bits(v4(o, g + 0x10)), "frame {n} puff {k} pos");
            assert_eq!((p.life, p.size.to_bits(), p.alpha.to_bits()), (i(o, g), f(o, g + 0x20).to_bits(), f(o, g + 0x28).to_bits()), "frame {n} puff {k}");
            seen.wet_puffs += (b.wet && p.life == 20) as usize;
        }

        // the crater: shown from the smash landing until its model ends
        let crater_live = o[0xe6c] != 0;
        if crater_cut {
            crater_cut = crater_live;
            b.crater.live = crater_live;
        } else {
            assert_eq!(b.crater.live, crater_live, "frame {n} crater live");
            if crater_live {
                if b.crater.times()[1] == 0.0 {
                    seen.craters += 1;
                    let want: Vec<u32> = (0..16).map(|k| f(o, CRATER_AT + 4 * k).to_bits()).collect();
                    assert_eq!(b.crater_at.as_flattened().iter().map(|v| v.to_bits()).collect::<Vec<_>>(), want, "frame {n} crater matrix");
                }
                model_matches(&b.crater, &crater_wt, &s[m1..], &format!("frame {n} crater"));
                seen.crater_frames += 1;
            }
        }
        // the dust cloud a dry smash landing raises
        let dust = i(o, DUST) > 0;
        if dust_cut {
            dust_cut = dust;
            if !dust {
                b.dust = None;
            }
        } else {
            assert_eq!(b.dust.is_some(), dust, "frame {n} dust");
            if let Some((d, dir, speed)) = &b.dust {
                assert_eq!(bits(d.pos), bits(v4(o, DUST + 0x10)), "frame {n} dust pos");
                assert_eq!(bits(*dir), bits(v4(o, DUST_DIR)), "frame {n} dust drift");
                assert_eq!((d.life, d.size.to_bits(), d.alpha.to_bits(), speed.to_bits()), (i(o, DUST), f(o, DUST + 0x20).to_bits(), f(o, DUST + 0x28).to_bits(), f(o, DUST_SPEED).to_bits()), "frame {n} dust");
                seen.dust_frames += 1;
            }
        }

        // the ring object: the ring model, or on a wet court the spray in its place
        let (ring_live, spray_live) = (o[0xd10] != 0, o[0xd11] != 0);
        if b.ring.live && b.ring.times()[1] == 0.0 {
            ring_cut = false;
            seen.rings += 1;
            let want: Vec<u32> = (0..16).map(|j| f(o, 0xd20 + 4 * j).to_bits()).collect();
            assert_eq!(b.ring_at.as_flattened().iter().map(|v| v.to_bits()).collect::<Vec<_>>(), want, "frame {n} ring matrix");
        }
        if ring_cut {
            ring_cut = ring_live;
            b.ring.live = ring_live;
        } else {
            assert_eq!(b.ring.live, ring_live, "frame {n} ring live");
            if ring_live {
                let p = &s[m0..];
                let t = b.ring.times();
                assert_eq!(bits([t[0], t[1]]), bits([f(p, 0x38), f(p, 0xe0 + 0x1c)]), "frame {n} ring times");
                for (j, &tg) in wt.iter().enumerate() {
                    assert_eq!(b.ring.weights[tg].to_bits(), f(p, 0x140 + 0x28 * j + 0x24).to_bits(), "frame {n} ring weight {j}");
                }
                seen.ring_frames += 1;
            }
        }
        let Some(sp) = b.spray.as_mut() else {
            assert!(!spray_live || !spray, "frame {n}: spray shown");
            continue;
        };
        // a spray the port starts as the game does (one forced shown while being waited out ends at 0 too)
        if sp.live && sp.times()[1] == 0.0 && f(&s[m2..], 0xe0 + 0x1c) == 0.0 {
            spray_cut = false;
            seen.sprays += 1;
            let want: Vec<u32> = (0..16).map(|j| f(o, 0xd20 + 4 * j).to_bits()).collect();
            assert_eq!(b.ring_at.as_flattened().iter().map(|v| v.to_bits()).collect::<Vec<_>>(), want, "frame {n} spray matrix");
        }
        let sp = b.spray.as_mut().unwrap();
        if spray_cut {
            spray_cut = spray_live;
            sp.live = spray_live;
        } else {
            assert_eq!(sp.live, spray_live, "frame {n} spray live");
            if spray_live {
                model_matches(sp, &spray_wt, &s[m2..], &format!("frame {n} spray"));
                seen.spray_frames += 1;
            }
        }
    }
    eprintln!("{} frames: {seen:?}", frames.len());
    seen
}

/// The red landing marker (`taguchi/other/chakudan_p`, `PCDATA/PCCG0.XB`; `tools/record_marker.py 8`: the marker
/// object's second model): its looping pulse is a model like the others, so the
/// European program plays its keys at 96 ticks a frame and it wraps every 100 frames, not 120. From each wrap the
/// game makes, every frame's morph clock and weights match the port's, bit for bit.
#[test]
fn landing_marker_fifty() {
    let Some((data, disc)) = recording("marker_eu.bin") else { return };
    let mut iso = disc.iso();
    let arc_data = iso.read("PCDATA/PCCG0.XB").unwrap();
    let arc = Archive::parse(&arc_data).unwrap();
    let get = |ext: &str| arc.entries.iter().find(|e| e.name.replace('\\', "/").to_ascii_lowercase().ends_with(&format!("taguchi/other/chakudan_p.{ext}"))).map(|e| arc.read(e).unwrap());
    let m = mdl::parse(&get("mdl").unwrap()).unwrap();
    let mats = mtl::parse(&get("mtl").unwrap(), get("mti").as_deref()).unwrap().materials;
    let mo = mor::parse(&get("mor").unwrap(), 1).unwrap();
    let wt: Vec<usize> = mo.tracks.iter().filter_map(|t| m.morph_names.iter().position(|n| *n == t.name)).collect();
    let mut red = Effect::new(&m, &ani::Anim { ticks_per_frame: 1, tracks: vec![] }, &mo, &mor::parse(&get("mta").unwrap(), 1).unwrap(), &mats);
    red.looping = true;
    let mut red = red.for_build(Build::Europe);

    // header: per model (first, second) MOR entry count; per frame vsync, marker object 0x200, per model {model
    // 0x80, MOR player 0x30, MTA player 0x30, MOR entries 0x28 each}
    let counts = [i(&data, 0) as usize, i(&data, 4) as usize];
    let msz = |n: usize| 0x80 + 0x60 + 0x28 * n;
    let at = 4 + 0x200 + msz(counts[0]);
    let size = at + msz(counts[1]);
    assert_eq!(wt.len(), counts[1], "the second model is the red marker");
    let frames: Vec<&[u8]> = data[8..].chunks_exact(size).collect();
    let gap = gaps(&frames);
    let clock = |s: &[u8]| f(s, at + 0x80 + 0x1c);
    // the pulse only plays while the marker shows, and a frame period that ran two game updates moves it two frames:
    // the port picks the game's clock up after a skipped frame and steps as far as the game's moved
    let (mut synced, mut wraps, mut checked) = (false, 0, 0);
    for n in 1..frames.len() {
        let (was, s) = (frames[n - 1], frames[n]);
        if gap[n] != 1 {
            synced = false;
            continue;
        }
        if clock(s) == clock(was) {
            continue;
        }
        if clock(s) < clock(was) {
            assert_eq!(clock(was), 99.0, "frame {n}: the game wraps after 100 frames");
            wraps += 1;
        }
        if synced {
            let steps = (clock(s) - clock(was)).rem_euclid(100.0) as usize;
            (0..steps).for_each(|_| red.tick());
        } else {
            red.start();
            for _ in 0..200 {
                if red.times()[1] == clock(s) {
                    break;
                }
                red.tick();
            }
            synced = true;
        }
        assert_eq!(red.times()[1].to_bits(), clock(s).to_bits(), "frame {n} clock");
        for (j, &tg) in wt.iter().enumerate() {
            assert_eq!(red.weights[tg].to_bits(), f(s, at + 0xe0 + 0x28 * j + 0x24).to_bits(), "frame {n} weight {j}");
        }
        checked += 1;
    }
    eprintln!("{wraps} wraps, {checked} frames");
    assert!(wraps >= 5 && checked >= 400);
}

/// The yellow smash marker (`taguchi/other/smash_p`, `PCDATA/PCCG0.XB`; `fixtures/b1126/marker_eu.bin`:
/// `MARKER_HUMANS=0,2 MARKER_LOBS=1,3 tools/record_marker.py 8 8000`, the marker object's first model, shown for the
/// near team while the far team's strokes are forced to lobs): a held one-shot played like the other models, its
/// keys at 96 ticks a frame, so its morph track ends after 87.5 frames, not 105, and its fade after 100, not 120.
/// From each showing the game starts, every frame's morph and alpha clocks and morph weights match the port's.
#[test]
fn smash_marker_fifty() {
    let Some((data, disc)) = recording_in("b1126", "marker_eu.bin") else { return };
    let mut iso = disc.iso();
    let arc_data = iso.read("PCDATA/PCCG0.XB").unwrap();
    let arc = Archive::parse(&arc_data).unwrap();
    let get = |ext: &str| arc.entries.iter().find(|e| e.name.replace('\\', "/").to_ascii_lowercase().ends_with(&format!("taguchi/other/smash_p.{ext}"))).map(|e| arc.read(e).unwrap());
    let m = mdl::parse(&get("mdl").unwrap()).unwrap();
    let mats = mtl::parse(&get("mtl").unwrap(), get("mti").as_deref()).unwrap().materials;
    let mo = mor::parse(&get("mor").unwrap(), 1).unwrap();
    let wt: Vec<usize> = mo.tracks.iter().filter_map(|t| m.morph_names.iter().position(|n| *n == t.name)).collect();
    let mut yellow = Effect::new(&m, &ani::Anim { ticks_per_frame: 1, tracks: vec![] }, &mo, &mor::parse(&get("mta").unwrap(), 1).unwrap(), &mats);
    yellow.hold = true;
    let mut yellow = yellow.for_build(Build::Europe);

    // the same layout as landing_marker_fifty's; the yellow marker is the first model
    let counts = [i(&data, 0) as usize, i(&data, 4) as usize];
    let msz = |n: usize| 0x80 + 0x60 + 0x28 * n;
    let at = 4 + 0x200;
    let size = at + msz(counts[0]) + msz(counts[1]);
    assert_eq!(wt.len(), counts[0], "the first model is the yellow marker");
    let frames: Vec<&[u8]> = data[8..].chunks_exact(size).collect();
    let gap = gaps(&frames);
    let (morph, alpha) = (|s: &[u8]| f(s, at + 0x80 + 0x1c), |s: &[u8]| f(s, at + 0xb0 + 0x1c));
    // the game moves the clocks only while the marker shows and starts them from 0 for each new smash point; after a
    // skipped frame the port picks the game's clock up again, as for the red marker
    let (mut synced, mut shows, mut checked, mut longest) = (false, 0, 0, 0.0f32);
    for n in 1..frames.len() {
        let (was, s) = (frames[n - 1], frames[n]);
        if gap[n] != 1 || morph(s) < 0.0 {
            synced = false;
            continue;
        }
        if morph(s) == morph(was) && alpha(s) == alpha(was) {
            continue;
        }
        if morph(s) < morph(was) || !synced {
            yellow.start();
            for _ in 0..200 {
                if yellow.times()[1] == morph(s) {
                    break;
                }
                yellow.tick();
            }
            shows += (morph(s) == 0.0) as usize;
            synced = true;
        } else {
            let steps = (alpha(s) - alpha(was)) as usize;
            (0..steps).for_each(|_| yellow.tick());
        }
        let t = yellow.times();
        assert_eq!(bits([t[1], t[2]]), bits([morph(s), alpha(s)]), "frame {n} clocks");
        for (j, &tg) in wt.iter().enumerate() {
            assert_eq!(yellow.weights[tg].to_bits(), f(s, at + 0xe0 + 0x28 * j + 0x24).to_bits(), "frame {n} weight {j}");
        }
        longest = longest.max(alpha(s));
        checked += 1;
    }
    eprintln!("{shows} showings, {checked} frames, the longest to {longest}");
    assert!(shows >= 5 && checked >= 300);
}
