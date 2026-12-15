//! Positional sounds of a recorded bot match (`fixtures/sound_s05.bin`, not in git; made by
//! `tools/record_sound.py 5 …` from save-state slot 5, court 10): every ball bounce plays at the bearing and distance
//! `sound::place` gives for the ball, and every court sound the driver keyed on got the voice volume our chain gives
//! from the play's bearing and volume — `sound::stereo` into the sequence volume, the court bank's volume, the tone
//! (resolved from the key-on's ADSR and sample address) and `Level::volume`. Skips without the recording or disc.

mod discs;
use hst_data::exe::Release;
use hst_data::fixture;
use hst_data::{exe, snd::{Bank, Level}, xb::Archive};
use hst_sim::sound::{self, Bounces};

/// The Japanese bot match (`tools/record_sound.py 8 7000 … hits` on the Japanese game from
/// `fixtures/m163a1a/jp-bot-match.p2s`: court 2, singles, characters 0 and 1): its court sound banks differ from the
/// US ones (fewer of its tones match the US key-ons), so its court and gallery checks read its own match.
const JAPAN_HITS: &str = "m163a1a/jp-hits.bin";
/// A release's recording for the court-bank checks.
struct Recorded {
    name: &'static str,
    /// The size of its hit block (`samples`).
    extra: usize,
    court: u32,
    /// The court surface's collision material (court 10's 1, court 2's 34).
    surface: u8,
    /// Players in the match (doubles 4).
    players: u32,
}

/// Each release's court-bank recording: `us` (`sound_s05.bin` or a `hits` one) on the US and European discs (the
/// European disc has the US banks), [`JAPAN_HITS`] on the Japanese one.
fn court_recording(disc: &fixture::Disc, us: &'static str) -> Recorded {
    match disc.release {
        Release::Japan => Recorded { name: JAPAN_HITS, extra: 0x330, court: 2, surface: 34, players: 2 },
        _ => Recorded { name: us, extra: if us.starts_with("hits") { 0x330 } else { 0 }, court: 10, surface: 1, players: 4 },
    }
}
/// The releases whose players' voice banks a recording holds (the US disc's in `hits_s05`/`hits_s04`, the European
/// disc's in `m169/eu-hits.bin`, the Japanese disc's in [`JAPAN_SHOUTS`]): each release has voices of its own.
const VOICES: &[Release] = &[Release::Us, Release::Europe, Release::Japan];
/// The Japanese doubles bot match (`tools/record_sound.py 8 9000 … hits` from `fixtures/m163a1a/jp-dbl-match.p2s`:
/// court 2, four COMs, characters 0, 1, 2 and 0, player 3 on character 0's voice b; banks in
/// `m163a1a/spu_jp_dbl.csv`): the Japanese singles match loads no doubles voice banks.
const JAPAN_SHOUTS: &str = "m163a1a/jp-dbl-hits.bin";
/// The releases whose gallery (crowd) banks have every call the US crowd makes: the Japanese singles banks lack one
/// shout key (`gallery_banks_have_every_call`).
const GALLERY: &[Release] = &[Release::Us, Release::Europe];

/// A sequence's own volume, as a play that isn't placed keys on at.
const FULL_SEQ: u32 = 0x7f;

const CONTACTS: usize = 4 + 0x290 * 2 + 0x40;
const FIX: usize = CONTACTS + 6 * 0x50;

fn u(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}

struct Sample<'a> {
    vsync: u32,
    ball: &'a [u8],
    /// The rally block from 0x3165f0 (serve faults at +0x18).
    rally: &'a [u8],
    /// The live ball's first 6 contact records, 0x50 bytes each: position at +0x10, material at +0x40.
    contacts: &'a [u8],
    /// The library's last positional play: bearing, distance, volume after falloff.
    play: [i32; 3],
    /// `hits_s05.bin` only: the hit state block `tools/record_sound.py` appends after the play.
    hit: &'a [u8],
    /// Ring commands {cmd, voice, word8, wordC} written this frame.
    cmds: Vec<[u32; 4]>,
}

/// `extra` is the size of the block between the play and the command count (0, or 0x330 with hit state).
fn samples(d: &[u8], extra: usize) -> Vec<Sample<'_>> {
    let mut out = Vec::new();
    let mut o = 0;
    while o + FIX + 16 + extra <= d.len() {
        let n = u(d, o + FIX + 12 + extra) as usize;
        let c = o + FIX + 16 + extra;
        if c + 16 * n > d.len() {
            break;
        }
        let cmds = (0..n).map(|i| std::array::from_fn(|k| u(d, c + 16 * i + 4 * k))).collect();
        out.push(Sample { vsync: u(d, o), ball: &d[o + 4..o + 4 + 0x290], rally: &d[o + 4 + 0x520..CONTACTS + o], contacts: &d[o + CONTACTS..o + FIX], play: std::array::from_fn(|k| u(d, o + FIX + 4 * k) as i32), hit: &d[o + FIX + 12..c - 4], cmds });
        o = c + 16 * n;
    }
    out
}

type Key = ((u16, u16), u32, [i16; 2]);

/// The disc's tables and court 10's bank, as slot 5 has it in SPU RAM.
struct Court {
    pan: Vec<u16>,
    gain: Vec<u16>,
    stereo: [Vec<i32>; 2],
    bank_volume: u32,
    hd: Vec<u8>,
    bd_len: u32,
    /// Where the bank sits in SPU RAM (`BASE` for slot 5).
    base: u32,
}

const BASE: u32 = 0x7f1c0; // where slot 5 has co_se10 in SPU RAM (spu_s05.csv); the Japanese match its co_se02 too

impl Court {
    /// The recording `name` and court 10 on `disc`; `None` (test skipped) without the recording.
    fn load(name: &str, disc: &fixture::Disc) -> Option<(Vec<u8>, Self)> {
        Self::load_on(name, disc, 10)
    }

    /// The recording `name` and court `n`'s sound bank on `disc` (at [`BASE`]).
    fn load_on(name: &str, disc: &fixture::Disc, n: u32) -> Option<(Vec<u8>, Self)> {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let Ok(data) = fixture::read(format!("{root}/fixtures/{name}")) else {
            fixture::skip(format_args!("recording missing, skipped"));
            return None;
        };
        let mut iso = disc.iso();
        let elf = iso.read("SCUS_976.10").unwrap();
        let (pan, gain) = exe::sound_tables(&elf).unwrap();
        let stereo = exe::stereo_tables(&elf).unwrap();
        let bank_volume = exe::bank_volumes(&elf).unwrap()[0];
        assert_eq!(bank_volume, 118);
        let xb = iso.read(&format!("SND/COURT/C_SND{n:02}A.XB0")).unwrap();
        let arc = Archive::parse(&xb).unwrap();
        let read = |name: &str| arc.read(arc.entries.iter().find(|e| e.name.replace('\\', "/").ends_with(name)).unwrap()).unwrap();
        let (hd, bd) = (read(&format!("data/sound/SE/court/co_se{n:02}.hd")), read(&format!("data/sound/SE/court/co_se{n:02}.bd")));
        Some((data, Self { pan, gain, stereo, bank_volume, hd, bd_len: bd.len() as u32, base: BASE }))
    }

    /// One-shot key-ons of court sounds: ADSR, sample address and volume L/R of one voice. Without `next` only
    /// those at play speed 1 (scale 0x1000); with it any speed, also with the L/R the voice gets in `next`.
    fn keyed(&self, x: &Sample, next: Option<&Sample>) -> Vec<Key> {
        let mut out = Vec::new();
        for c2 in x.cmds.iter().filter(|c| c[0] == 2 && c[3] != 8) {
            let find = |cmd| x.cmds.iter().find(|c| c[0] == cmd && c[1] == c2[1]);
            if let (Some(c3), Some(c1), Some(c4)) = (find(3), find(1), find(4))
                && (next.is_some() || c4[3] & 0xffff == 0x1000)
                && (self.base..self.base + self.bd_len).contains(&c3[2])
            {
                let later = next.and_then(|n| n.cmds.iter().find(|c| c[0] == 1 && c[1] == c2[1]));
                for c1 in [Some(c1), later].into_iter().flatten() {
                    out.push(((c2[2] as u16, c2[3] as u16), c3[2], [c1[2] as i16, c1[3] as i16]));
                }
            }
        }
        out
    }

    /// A key-on is a tone of one of `keys` (program, key) played at `[bearing, _, volume]`.
    fn gives(&self, &(adsr, addr, want): &Key, [angle, _, volume]: [i32; 3], keys: impl IntoIterator<Item = (usize, usize)>) -> bool {
        let bank = Bank::parse(&self.hd).unwrap();
        let seq = sound::stereo(volume, angle, &self.stereo).map(|x| x as u32);
        keys.into_iter().any(|(p, k)| {
            bank.key_ons(p, k).into_iter().flatten().any(|e| {
                let (Some(t), Some(set)) = (bank.tone(e.set as usize, e.note), bank.set_volume(e.set as usize)) else { return false };
                let mut l = Level { seq, bank: self.bank_volume, velocity: e.velocity as u32, pan: [0x40; 3], ..Default::default() };
                l.tone(set, t, &self.gain);
                t.adsr() == adsr && self.base + t.sample() as u32 == addr && l.volume(&self.pan) == want
            })
        })
    }

    fn gives_any(&self, key: &Key, play: [i32; 3]) -> bool {
        self.gives(key, play, (0..128).flat_map(|p| (0..128).map(move |k| (p, k))))
    }
}

#[test]
fn positional_sounds_match_the_game() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let rec = court_recording(&disc, "sound_s05.bin");
        let Some((data, court)) = Court::load_on(rec.name, &disc, rec.court) else { return };
        let s = samples(&data, rec.extra);
        let keyed = |x: &Sample| court.keyed(x, None);
        let gives = |k: &Key, play| court.gives_any(k, play);
        let (mut bounces, mut keys, mut missed) = (0, 0, 0);
        for w in s.windows(3) {
            let (a, b) = (&w[0], &w[1]);
            let n = u(b.ball, 0x224) as usize;
            // a live bounce (first or second) on the court surface plays at the contact point, volume 0x80, keyed
            // this frame or the next (dead-ball bounces and other materials have their own keys and conditions: N3c4)
            if n > u(a.ball, 0x224) as usize && n <= 2 && b.contacts[(n - 1) * 0x50 + 0x40] == rec.surface {
                let pos = std::array::from_fn(|k| f32::from_bits(u(b.contacts, (n - 1) * 0x50 + 0x10 + 4 * k)));
                let (angle, dist) = sound::place(pos);
                let play = [angle, dist, sound::falloff(0x80, dist)];
                // (its key-on can carry the voice's unplaced volume, the L/R following the next frame: seen on the
                // Japanese match)
                let unplaced = disc.release == Release::Japan && w[1..].iter().zip(&w[2..]).flat_map(|(x, next)| court.keyed(x, Some(next))).any(|k| gives(&k, play));
                assert!(unplaced || w[1..].iter().flat_map(keyed).any(|k| gives(&k, play)), "bounce {n} at {pos:?}: {play:?}");
                bounces += 1;
            }
            // the recording only holds each frame's last play; a key-on of an earlier play that frame is not checkable,
            // nor three or more voices starting one sample at once (court 2's ambience, not a positional play)
            let now = keyed(b);
            for k in now.iter().filter(|k| disc.release != Release::Japan || now.iter().filter(|x| x.1 == k.1).count() < 3) {
                if gives(k, b.play) || gives(k, a.play) {
                    keys += 1;
                } else {
                    missed += 1;
                }
            }
        }
        eprintln!("{bounces} bounces, {keys} court key-ons ({missed} of other plays)");
        // court 2 has more plays the recording can't place (a sample keyed every 38 frames at its own level, a hit's
        // first tones under its crisp one)
        let other = if disc.release == Release::Japan { 1 } else { 2 };
        assert!(bounces >= 10 && keys >= 60 && keys > other * missed);
    }
}

/// Every racket hit of a recorded doubles bot match (`fixtures/hits_s05.bin`, `tools/record_sound.py 5 … hits`):
/// `sound::hit_sounds` from the hit's state gives the court key-ons the driver started — volume after falloff from
/// the ball, L/R from the bearing — and the play-speed scale word the next frame.
#[test]
fn hit_sounds_match_the_game() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let rec = court_recording(&disc, "hits_s05.bin");
        let Some((data, court)) = Court::load_on(rec.name, &disc, rec.court) else { return };
        let s = samples(&data, rec.extra);
        let i = |b: &[u8], o: usize| u(b, o) as i32;
        // hit block: effects state from +0xb8, rally from 0x423040 at 0x68, players 0 and 1 from +0x3e90 at 0xf0
        let (fx, rally, players) = (|o: usize| o - 0xb8, 0x68, |p: usize, o: usize| 0xf0 + 0x120 * p + o - 0x3e90);
        let (mut hits, mut keys) = (0, 0);
        for k in 1..s.len() - 2 {
            let (a, h) = (s[k - 1].hit, s[k].hit);
            let (n, hitter) = (i(h, rally + 0x20), i(h, rally + 0x18));
            if n == i(a, rally + 0x20) || n == 0 {
                continue;
            }
            let p = hitter as usize;
            let rec = fx(0xd8 + 8 * p);
            let gap = (p < 2 && h[players(p, 0x3f07)] != 0).then(|| i(h, players(p, 0x3f08)));
            let hit = |random_bit| sound::Hit {
                branch: h[rec + 5],
                grade: h[rec + 4],
                offset: i(h, rec),
                kind: i(h, fx(0xd0)),
                framed: h[fx(0xbc)] != 0,
                dull: h[fx(0xbd)] != 0,
                power_gap: gap,
                random_bit,
                hits: n,
                strong_toss: i(h, players(0, 0x3ea0)) == 1,
                solo: i(h, 0x48 + 4) == 1,
                build: if disc.release == Release::Japan { hst_sim::build::Build::Japan } else { hst_sim::build::Build::Us },
            };
            // the ball where it was hit, this frame or the last: the recorded play (hit sounds, or the flight sound
            // started after them) has its bearing and distance; either frame's place may be the hit's
            let places: Vec<(i32, i32)> = s[k - 1..=k]
                .iter()
                .map(|x| sound::place(std::array::from_fn(|j| f32::from_bits(u(x.ball, 0xe0 + 4 * j)))))
                .filter_map(|(angle, dist)| {
                    // on the Japanese match a hit at the listener's feet played 1 m out at the ball's bearing
                    let near = |x: &&Sample| x.play[0] == angle && dist == 0 && x.play[1] == 1 && disc.release == Release::Japan;
                    s[k..=k + 1].iter().find(|x| x.play[..2] == [angle, dist]).or_else(|| s[k..=k + 1].iter().find(near)).map(|x| (angle, x.play[1]))
                })
                .take(if disc.release == Release::Japan { 2 } else { 1 })
                .collect();
            assert!(!places.is_empty(), "hit {n} at frame {k}: no play at the ball, {:?}", s[k].play);
            // a hit's key-on can carry the voice's unplaced volume, its L/R following the next frame
            let window: Vec<Key> = (k..=k + 1).flat_map(|j| court.keyed(&s[j], Some(&s[j + 1]))).collect();
            let keyed_at = |(angle, dist): (i32, i32), pl: &sound::Play| {
                let play = [angle, dist, sound::falloff(pl.volume, dist)];
                window.iter().filter(|w| court.gives(w, play, [(pl.program as usize, pl.key as usize)])).count()
            };
            // ponytail: slot 9 (framed hits) is the character's bank, not recorded here — its plays are not checked
            let court_plays = |hit| sound::hit_sounds(&hit).into_iter().filter(|pl| pl.slot == 0).collect::<Vec<_>>();
            let Some((place, plays)) = [false, true]
                .map(|r| court_plays(hit(r)))
                .into_iter()
                .flat_map(|p| places.iter().map(move |&at| (at, p.clone())))
                .find(|(at, p)| p.iter().all(|pl| keyed_at(*at, pl) > 0))
            else {
                panic!("hit {n} at frame {k}: {:?} / {:?} not keyed in {window:x?}", hit(false), court_plays(hit(false)))
            };
            // and no crisp tone (program 6 key 4, at the volume the build plays it) where none is due
            if !plays.iter().any(|pl| (pl.program, pl.key) == (6, 4)) {
                let crisp = [0x62, 0x20].map(|volume| keyed_at(place, &sound::Play { slot: 0, program: 6, key: 4, volume, speed: 1.0 }));
                assert_eq!(crisp, [0, 0], "hit {n} at frame {k}: a crisp tone keyed, none due for {:?}", hit(false));
            }
            for pl in &plays {
                keys += keyed_at(place, pl);
                if pl.speed != 1.0 {
                    let word = sound::speed_word(pl.speed);
                    assert!(s[k..k + 3].iter().flat_map(|x| &x.cmds).any(|c| c[0] == 4 && c[3] & 0xffff == word), "hit {n}: scale {word:#x}");
                }
            }
            hits += 1;
        }
        eprintln!("{hits} hits, {keys} key-ons");
        assert!(hits >= 25);
    }
}

/// The swing whooshes of the same match: every hit whose swing `sound::swing_sound` gives a whoosh (first serves,
/// smashes) had program 4 key 0 keyed shortly before it, and no other swing did; a serve's plays at the recorded
/// bearing (the whoosh is that frame's last play).
#[test]
fn swing_sounds_match_the_game() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let Some((data, court)) = Court::load("hits_s05.bin", &disc) else { return };
        let s = samples(&data, 0x330);
        let i = |b: &[u8], o: usize| u(b, o) as i32;
        let bank = Bank::parse(&court.hd).unwrap();
        let sw = sound::SWING;
        // frames where a whoosh tone keys on (any volume)
        let whooshes: Vec<usize> = (0..s.len())
            .filter(|&k| {
                s[k].cmds.iter().filter(|c| c[0] == 2 && c[3] != 8).any(|c2| {
                    let Some(c3) = s[k].cmds.iter().find(|c| c[0] == 3 && c[1] == c2[1]) else { return false };
                    bank.key_ons(sw.program as usize, sw.key as usize).into_iter().flatten().any(|e| {
                        bank.tone(e.set as usize, e.note).is_some_and(|t| t.adsr() == (c2[2] as u16, c2[3] as u16) && BASE + t.sample() as u32 == c3[2])
                    })
                })
            })
            .collect();
        let (fx, rally) = (|o: usize| o - 0xb8, 0x68);
        let mut expected = 0;
        for k in 8..s.len() {
            let (a, h) = (s[k - 1].hit, s[k].hit);
            let (n, hitter) = (i(h, rally + 0x20), i(h, rally + 0x18));
            if n == i(a, rally + 0x20) || n == 0 {
                continue;
            }
            let rec = fx(0xd8 + 8 * hitter as usize);
            let (branch, kind) = (h[rec + 5], i(h, fx(0xd0)));
            let faults = i(s[k].rally, 0x18);
            let want = sound::swing_sound(branch, kind, faults).is_some();
            let near: Vec<usize> = whooshes.iter().copied().filter(|&w| (k - 8..=k).contains(&w)).collect();
            assert_eq!(!near.is_empty(), want, "hit {n} at frame {k}: branch {branch} kind {kind} faults {faults}, whooshes {near:?}");
            if want {
                expected += 1;
            }
            if want && branch == 0 {
                let w = near[0];
                let play = [s[w].play[0], s[w].play[1], sound::falloff(sw.volume, s[w].play[1])];
                assert!(court.keyed(&s[w], None).iter().any(|key| court.gives(key, play, [(4, 0)])), "serve whoosh at {w}: {play:?}");
            }
        }
        eprintln!("{expected} whooshes");
        assert!(expected >= 6 && expected == whooshes.len());
    }
}

/// The bounce sounds of the same match: every bounce `sound::Bounces` gives sounds for (court bounces, the ground
/// beyond, the net) keyed its program 2 plays at the contact record's point, this frame or the next. Bounce sounds
/// stop once the point is decided: the double bounce still plays, the dead ball after it does not (until the next
/// serve). Program 2 key 0 keyed only for those, bar two plays well away from the ball a moment after a point.
#[test]
fn bounce_sounds_match_the_game() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let Some((data, court)) = Court::load("hits_s05.bin", &disc) else { return };
        let s = samples(&data, 0x330);
        let mut iso = disc.iso();
        let materials = hst_sim::court::materials(&exe::Game::new(&iso.read("SYSTEM.CNF").unwrap(), &iso.read("ZZBIN/GAME.BIN").unwrap()).unwrap());
        let bank = Bank::parse(&court.hd).unwrap();
        let i = |b: &[u8], o: usize| u(b, o) as i32;
        let f = |b: &[u8], o: usize| f32::from_bits(u(b, o));
        // court bounce tones (program 2 key 0) keyed, at any volume
        let tone = |k: usize| {
            s[k].cmds.iter().filter(|c| c[0] == 2 && c[3] != 8).filter(|c2| {
                let Some(c3) = s[k].cmds.iter().find(|c| c[0] == 3 && c[1] == c2[1]) else { return false };
                bank.key_ons(2, 0).into_iter().flatten().any(|e| bank.tone(e.set as usize, e.note).is_some_and(|t| t.adsr() == (c2[2] as u16, c2[3] as u16) && BASE + t.sample() as u32 == c3[2]))
            }).count()
        };
        let heard: usize = (0..s.len()).map(tone).sum();
        let (fx, rally) = (|o: usize| o - 0xb8, 0x68);
        let mut bounces = Bounces::default();
        let (mut plays, mut zeros, mut superseded, mut dead) = (0, 0, 0, false);
        for k in 1..s.len() - 2 {
            let n = i(s[k].ball, 0x224);
            // ponytail: the point is decided by the double bounce here (no bounce in this match lands out)
            dead &= n != 0;
            let bounce = (n != i(s[k - 1].ball, 0x224) && n > 0 && !dead).then(|| (n, &materials[s[k].contacts[(n as usize - 1) * 0x50 + 0x40] as usize]));
            dead |= n >= 2;
            let h = s[k].hit;
            let hitter = i(h, rally + 0x18);
            let smash = (hitter >= 0 && h[fx(0xd8 + 8 * hitter as usize) + 5] == 4).then(|| sound::kmh(std::array::from_fn(|j| f(s[k].ball, 0x140 + 4 * j))));
            for pl in bounces.frame(bounce, smash) {
                let (n, _) = bounce.unwrap();
                let pos = std::array::from_fn(|j| f(s[k].contacts, (n as usize - 1) * 0x50 + 0x10 + 4 * j));
                let (angle, dist) = sound::place(pos);
                let play = [angle, dist, sound::falloff(pl.volume, dist)];
                let window: Vec<Key> = (k..=k + 1).flat_map(|j| court.keyed(&s[j], Some(&s[j + 1]))).collect();
                let found = |play| window.iter().any(|w| court.gives(w, play, [(2, pl.key as usize)]));
                if !found(play) {
                    // a later play of the same key that frame took the voice over (one recorded play a frame)
                    assert!((k..=k + 1).any(|j| s[j].play != play && found(s[j].play)), "bounce {n} at frame {k} {pos:?}: {pl:?} {play:?}");
                    superseded += 1;
                }
                if pl.speed != 1.0 {
                    let word = sound::speed_word(pl.speed);
                    assert!(s[k..k + 3].iter().flat_map(|x| &x.cmds).any(|c| c[0] == 4 && c[3] & 0xffff == word), "bounce {n} at {k}: scale {word:#x}");
                }
                plays += 1;
                zeros += (pl.key == 0) as usize;
            }
        }
        eprintln!("{plays} bounce plays ({zeros} key 0, {superseded} superseded), {heard} bounce tones keyed");
        assert!(plays >= 20 && superseded <= 1 && zeros + 2 == heard);
    }
}
/// The flight whistle (`sound::FLIGHT`): every lob and framed mis-hit of `hits_s05.bin` starts it; each later frame
/// its scale word is `flight_speed` of the ball height and its L/R the court chain for program 5 key 2 at the ball,
/// re-placed at 0x80 (from this frame's ball or the last, the recording's phase); it stops at the first bounce.
#[test]
fn flight_whistle_matches_the_game() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let Some((data, court)) = Court::load("hits_s05.bin", &disc) else { return };
        let s = samples(&data, 0x330);
        let f = |b: &[u8], o: usize| f32::from_bits(u(b, o));
        let ball = |k: usize| std::array::from_fn(|j| f(s[k].ball, 0xe0 + 4 * j));
        let (fx, rally) = (|o: usize| o - 0xb8, 0x68);
        // hits that start it: a lob (kind 3) or a framed mis-hit
        let mut want = Vec::new();
        for k in 1..s.len() {
            let (a, h) = (s[k - 1].hit, s[k].hit);
            let n = u(h, rally + 0x20);
            if n != 0 && n != u(a, rally + 0x20) && (u(h, fx(0xd0)) == 3 || h[fx(0xbc)] != 0) {
                want.push(k);
            }
        }
        let (mut voice, mut adsr, mut starts, mut frames) = (None, (0, 0), Vec::new(), 0);
        for k in 2..s.len() {
            for c in &s[k].cmds {
                match (c[0], voice) {
                    (2, _) if s[k].cmds.iter().any(|d| d[0] == 3 && d[1] == c[1] && d[2] == BASE + 0x9e30) => {
                        (voice, adsr) = (Some(c[1]), (c[2] as u16, c[3] as u16));
                        starts.push(k);
                    }
                    (3, Some(v)) if c[1] == v && c[2] != BASE + 0x9e30 => voice = None,
                    (4, Some(v)) if c[1] == v && k > *starts.last().unwrap() + 1 => {
                        assert!((k - 1..=k).any(|j| sound::speed_word(sound::flight_speed(ball(j)[1], 0.3, 10.0)) == c[3] & 0xffff), "frame {k}: scale {:x}", c[3]);
                        assert!((k - 2..=k).any(|j| u(s[j].ball, 0x224) == 0), "frame {k}: whistle after the bounce");
                        frames += 1;
                    }
                    (1, Some(v)) if c[1] == v && k > *starts.last().unwrap() => {
                        let key = (adsr, BASE + 0x9e30, [c[2] as i16, c[3] as i16]);
                        let at = |j| { let (angle, dist) = sound::place(ball(j)); [angle, dist, sound::falloff(0x80, dist)] };
                        let p = sound::FLIGHT;
                        assert!((k - 1..=k).any(|j| court.gives(&key, at(j), [(p.program as usize, p.key as usize)])), "frame {k}: L/R {key:?}");
                    }
                    _ => {}
                }
            }
        }
        eprintln!("{} whistles from hits {want:?}, keyed {starts:?}, {frames} frames", want.len());
        assert!(want.len() >= 5 && frames >= 200);
        assert!(want.iter().zip(&starts).all(|(&h, &k)| (h..=h + 1).contains(&k)) && want.len() == starts.len());
    }
}

/// The rush (`sound::Flight::Rush`): every hit `Flight::start` gives one to, and no other, keys program 5 key 6 at
/// the hit's speed band, re-placed at the ball every frame and stopped at the bounce. Will's special serve in the
/// user's recording (`special_serve.bin`, made from `serve_recording.p2m2` replayed from a state saved before the
/// toss; its court bank sits at 0x89b90), the same serve with the server's character poked to Lola's (10) a few
/// frames before the hit (`special_serve_lola.bin`: key 0 at play speed 1.5, full volume) and the smash of
/// `hits_s05.bin`.
#[test]
fn rushes_match_the_game() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let mut rushes = Vec::new();
        for (name, base) in [("special_serve.bin", 0x89b90), ("special_serve_lola.bin", 0x89b90), ("hits_s05.bin", BASE)] {
            let Some((data, mut court)) = Court::load(name, &disc) else { return };
            court.base = base;
            let s = samples(&data, 0x330);
            let f = |b: &[u8], o: usize| f32::from_bits(u(b, o));
            let ball = |k: usize| std::array::from_fn(|j| f(s[k].ball, 0xe0 + 4 * j));
            let vel = |k: usize| std::array::from_fn(|j| f(s[k].ball, 0x140 + 4 * j));
            let (fx, rally) = (|o: usize| o - 0xb8, 0x68);
            let at = |j: usize, volume| { let (angle, dist) = sound::place(ball(j)); [angle, dist, sound::falloff(volume, dist)] };
            let keyed = |k: usize| s[k].cmds.iter().any(|c| c[0] == 3 && c[2] == base + 0x2a9a0);
            let hits: Vec<usize> = (1..s.len()).filter(|&k| u(s[k].hit, rally + 0x20) != 0 && u(s[k].hit, rally + 0x20) != u(s[k - 1].hit, rally + 0x20)).collect();
            for &k in &hits {
                let h = s[k].hit;
                let who = u(h, rally + 0x18) as usize;
                let hit = sound::Hit { branch: h[fx(0xd8 + 8 * who) + 5], kind: u(h, fx(0xd0)) as i32, hits: u(h, rally + 0x20) as i32, framed: h[fx(0xbc)] != 0, ..Default::default() };
                let character = u(h, 0x48 + 8 + 4 * who) as i32;
                // special only changes character 10's rush: the serves are special (Will's bend), the bots' hits have no 10
                let special = name.starts_with("special");
                let Some(mut flight @ sound::Flight::Rush { play: p, .. }) = sound::Flight::start(&hit, character, special, sound::kmh(vel(k))) else {
                    assert!(!(k..k + 2).any(keyed), "{name} frame {k}: rush without a fast serve or smash");
                    continue;
                };
                let k = (k..k + 2).find(|&k| keyed(k)).unwrap_or_else(|| panic!("{name} frame {k}: no rush"));
                let key = court.keyed(&s[k], Some(&s[k])).into_iter().find(|key| key.1 == base + 0x2a9a0).unwrap();
                let pk = [(p.program as usize, p.key as usize)];
                assert!((k - 1..=k).any(|j| court.gives(&key, at(j, p.volume), pk)), "{name} frame {k}: {key:?}");
                let voice = s[k].cmds.iter().find(|c| c[0] == 3 && c[2] == key.1).unwrap()[1];
                let scale = s[k].cmds.iter().find(|c| c[0] == 4 && c[1] == voice).unwrap()[3];
                assert_eq!(scale & 0xffff, sound::speed_word(p.speed), "{name} frame {k}");
                let mut frames = 0;
                for j in k + 1.. {
                    if u(s[j].ball, 0x224) != 0 {
                        assert!((j..=j + 1).any(|i| s[i].cmds.iter().any(|c| c[0] == 2 && c[1] == voice && c[3] == 8)), "{name} frame {j}: no key-off at the bounce");
                        break;
                    }
                    let (play, fade) = flight.frame(ball(j)[1], sound::kmh(vel(j)), at(j, p.volume)[2]);
                    assert_eq!(fade, None, "{name} frame {j}");
                    // a frame the recorder missed lands in the next sample
                    let Some(c) = s[j].cmds.iter().rfind(|c| c[0] == 1 && c[1] == voice) else { continue };
                    let key = (key.0, key.1, [c[2] as i16, c[3] as i16]);
                    assert!((j - 1..=j).any(|i| court.gives(&key, at(i, play.volume), pk)), "{name} frame {j}: L/R {key:?}");
                    frames += 1;
                }
                rushes.push((name, k, character, hit.branch, p.key, p.volume, frames));
            }
        }
        eprintln!("rushes (fixture, frame, character, branch, key, volume, frames re-placed): {rushes:?}");
        assert!(rushes.len() >= 3 && rushes.iter().any(|r| r.3 == 4) && rushes.iter().any(|r| r.2 == 10 && r.4 == 0));
    }
}

/// The dive thud (`sound::dive_thud`): every dive of `hits_s05.bin` (a hit record with branch 3, missed ones too) keys
/// program 3 key 0 the next frame and again `dive_echo(4)` frames on, nothing else keys it, and the thud's triple
/// carries full volume.
#[test]
fn dive_thuds_match_the_game() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let Some((data, court)) = Court::load("hits_s05.bin", &disc) else { return };
        let s = samples(&data, 0x330);
        let bank = Bank::parse(&court.hd).unwrap();
        let thud = sound::dive_thud(0);
        let keyed = |x: &Sample| {
            x.cmds.iter().filter(|c| c[0] == 2 && c[3] != 8).any(|c2| {
                let Some(c3) = x.cmds.iter().find(|c| c[0] == 3 && c[1] == c2[1]) else { return false };
                bank.key_ons(thud.program as usize, thud.key as usize).into_iter().flatten().any(|e| bank.tone(e.set as usize, e.note).is_some_and(|t| t.adsr() == (c2[2] as u16, c2[3] as u16) && BASE + t.sample() as u32 == c3[2]))
            })
        };
        let dives: Vec<usize> = (0..s.len()).filter(|&k| (0..4).any(|p| s[k].hit[0xd4 - 0xb8 + p] != 0 && s[k].hit[0xd8 - 0xb8 + 8 * p + 5] == 3)).collect();
        let want: Vec<usize> = dives.iter().flat_map(|&k| [k + 1, k + 1 + sound::dive_echo(4) as usize]).collect();
        let heard: Vec<usize> = (0..s.len()).filter(|&k| keyed(&s[k])).collect();
        eprintln!("{} dives, thuds at {heard:?}", dives.len());
        assert_eq!(dives.len(), 2);
        assert_eq!(heard, want);
        assert_eq!(s[want[0]].play[2], thud.volume);
    }
}

/// The players' shouts in the same match (doubles, voice banks of `spu_s05.csv`), and in slot 4's (characters
/// 6, 4, 3, 11; `hits_s04.bin`, `record_sound.py 4 1800 … hits` with player 1 pressing ✕): every launch keys
/// `sound::stroke_shout`'s program on the hitter's own bank that frame or the next — always where the shout is
/// certain, never where it cannot be, by chance otherwise — and every dive program 3 as it starts (that frame or the next); each
/// key is in its range and programs 1 and 2 never repeat a player's last key; every player on their own character's
/// bank. No other stroke or dive shouts. Slot 5's one reaction voice is the one `rng::shared_draws_like_the_game` ports.
#[test]
fn shouts_match_the_game() {
    for disc in discs::present() {
        if !VOICES.contains(&disc.release) {
            eprintln!("skipped on {}: its players' voice banks are its own, and no doubles match of it is recorded", disc.name());
            continue;
        }
        eprintln!("on {}", disc.name());
        if disc.release == Release::Europe {
            // the European voices: a doubles match on court 6 (`m169/eu-hits.bin`, `record_sound.py … hits` from its
            // late-match state, banks of `spu_eu_late.csv`)
            // ponytail: its two reaction voices (73608, 75591) unchecked, no view recording of that run
            let Some((sure, banks, dives, whiffs, calls, _)) = shouts("m169/eu-hits.bin", "m169/spu_eu_late.csv", &disc) else { return };
            assert!(sure >= 6 && banks == 4 && dives == 6 && whiffs == 4 && calls == 0);
            continue;
        }
        if disc.release == Release::Japan {
            // ponytail: its three reaction voices (37766, 39652, 46393) unchecked, no view recording of that run
            let Some((sure, banks, dives, whiffs, calls, _)) = shouts(JAPAN_SHOUTS, "m163a1a/spu_jp_dbl.csv", &disc) else { return };
            assert!(sure >= 12 && banks == 4 && dives == 3 && whiffs == 1 && calls == 2);
            continue;
        }
        let Some((sure, banks, dives, whiffs, calls, reactions)) = shouts("hits_s05.bin", "spu_s05.csv", &disc) else { return };
        assert!(sure >= 10 && banks == 4 && dives == 2 && whiffs == 1 && calls == 3);
        // the one reaction voice `rng::shared_draws_like_the_game` draws from the port: player 1's program 7 key 1 on
        // frame 8539, heard in the next sample (its sequence keys on 11 frames in)
        assert_eq!(reactions, [(8540, 1, 7, 1)]);
        // slot 4: characters 3, 4, 6 and 11 (doubles, voice a)
        // ponytail: slot 4's reaction voices (8088, 8613, 9152) unchecked, no view recording of that run
        let Some((sure, banks, _, whiffs, _, _)) = shouts("hits_s04.bin", "spu_s04.csv", &disc) else { return };
        assert!(sure >= 3 && banks == 4 && whiffs == 6);
    }
}

/// A reaction voice: the vsync its sequence started, player, program, key.
type Reaction = (u32, usize, u8, u8);

/// The shouts of `recording` (doubles, `tools/record_sound.py … hits`) on the voice banks `spu` lists: certain,
/// players heard on their own bank, dive shouts, whiff shouts and call-outs, each checked as `shouts_match_the_game` says.
fn shouts(recording: &str, spu: &str, disc: &fixture::Disc) -> Option<(i32, usize, i32, usize, usize, Vec<Reaction>)> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let csv = fixture::read_to_string(format!("{root}/fixtures/{spu}")).ok()?;
    let (data, _) = Court::load(recording, disc)?;
    let mut iso = disc.iso();
    // the four players' banks: name, header, SPU address, sample size
    let mut banks = Vec::new();
    let rows: Vec<Vec<&str>> = csv.lines().map(|l| l.split(',').collect()).collect();
    for v in rows.iter().filter(|v| v[0] == "bank" && v[2].contains("/DBL/")) {
        let xb = iso.read(v[1]).unwrap();
        let arc = Archive::parse(&xb).unwrap();
        let read = |name: &str| arc.read(arc.entries.iter().find(|e| e.name.replace('\\', "/").ends_with(name)).unwrap()).unwrap();
        banks.push((v[2], read(v[2]), v[3].parse::<u32>().unwrap(), read(&v[2].replace(".hd", ".bd")).len() as u32));
    }
    assert_eq!(banks.len(), 4);
    let s = samples(&data, 0x330);
    // voice key-ons of frame k: bank index, program, key
    let heard = |k: usize| -> Vec<(usize, u8, u8)> {
        let x = &s[k];
        let mut out = Vec::new();
        for c2 in x.cmds.iter().filter(|c| c[0] == 2 && c[3] != 8) {
            let Some(c3) = x.cmds.iter().find(|c| c[0] == 3 && c[1] == c2[1]) else { continue };
            for (b, (_, hd, base, _)) in banks.iter().enumerate().filter(|(_, b)| (b.2..b.2 + b.3).contains(&c3[2])) {
                let bank = Bank::parse(hd).unwrap();
                let pk = (0..16).flat_map(|p| (0..16).map(move |k| (p, k))).find(|&(p, k)| {
                    bank.key_ons(p, k).into_iter().flatten().any(|e| bank.tone(e.set as usize, e.note).is_some_and(|t| t.adsr() == (c2[2] as u16, c2[3] as u16) && base + t.sample() as u32 == c3[2]))
                });
                out.push((b, pk.unwrap().0 as u8, pk.unwrap().1 as u8));
            }
        }
        out
    };
    let i = |b: &[u8], o: usize| u(b, o) as i32;
    let (fx, rally) = (|o: usize| o - 0xb8, 0x68);
    let (mut bank_of, mut last) = ([None; 4], [[None; 2]; 4]);
    let (mut sure, mut chance, mut dives, mut quiet) = (0, 0, 0, 0);
    let (mut launches, mut whiffs) = (Vec::new(), Vec::new());
    let mut check = |k: usize, p: usize, want: Option<u8>, may: Option<u8>| {
        let got: Vec<_> = (k..=k + 1).flat_map(&heard).filter(|v| v.1 < 6).collect();
        assert!(got.len() <= 1, "frame {k}: {got:?}");
        match (got.first(), want, may) {
            (None, None, _) => quiet += (may.is_none()) as i32,
            (Some(&(b, prog, key)), _, Some(m)) if prog == m && want.is_none_or(|w| w == m) => {
                assert_eq!(*bank_of[p].get_or_insert(b), b, "player {p} on two banks");
                assert!(key <= 1, "frame {k}: key {key}");
                if let 1 | 2 = prog {
                    let l = &mut last[p][prog as usize - 1];
                    assert_ne!(*l, Some(key), "frame {k}: player {p} repeats program {prog} key {key}");
                    *l = Some(key);
                }
                if prog == sound::DIVE_SHOUT { dives += 1 } else if want.is_some() { sure += 1 } else { chance += 1 }
            }
            (got, _, _) => panic!("frame {k} player {p}: heard {got:?}, want {want:?} / may {may:?}"),
        }
    };
    for k in 1..s.len() - 2 {
        let (a, h) = (s[k - 1].hit, s[k].hit);
        for p in 0..4 {
            if h[fx(0xd4) + p] != 0 && h[fx(0xd8) + 8 * p + 5] == 3 {
                check(k, p, Some(sound::DIVE_SHOUT), Some(sound::DIVE_SHOUT));
            } else if h[fx(0xd4) + p] != 0 && i(h, fx(0xd8) + 8 * p) == 999 {
                whiffs.push((k, p));
            }
        }
        let n = i(h, rally + 0x20);
        if n == i(a, rally + 0x20) || n == 0 {
            continue;
        }
        let p = i(h, rally + 0x18) as usize;
        launches.push((k, p));
        let rec = fx(0xd8 + 8 * p);
        let hit = |strong_toss| sound::Hit {
            branch: h[rec + 5],
            grade: h[rec + 4],
            offset: i(h, rec),
            kind: i(h, fx(0xd0)),
            framed: h[fx(0xbc)] != 0,
            dull: h[fx(0xbd)] != 0,
            strong_toss,
            ..Default::default()
        };
        if h[rec + 5] == 3 {
            continue;
        }
        // the toss is the hitter's own: players 0 and 1 are recorded; another server's toss may be either
        let toss = (p < 2).then(|| i(h, 0xf0 + 0x120 * p + 0x3ea0 - 0x3e90) == 1);
        let c = i(h, 0x50 + 4 * p);
        check(k, p, sound::stroke_shout(&hit(toss == Some(true)), c, 4, || 99), sound::stroke_shout(&hit(toss != Some(false)), c, 4, || 0));
    }
    eprintln!("{sure} certain shouts, {chance} by chance, {dives} dives, {quiet} quiet strokes; banks {bank_of:?}");
    // a missed swing shouts program 4 at its contact pose, 8–10 frames after the miss, unless the player's previous
    // swing (no launch since) was a whiff too: of a run of whiffs only the first shouts
    // ponytail: a swing with no ball for the player (no shot yet, or their own side hit last) has no miss motion
    // and no shout; the recordings tell them apart by timing only
    let mut shouted = 0;
    for &(k, p) in whiffs.iter().filter(|w| w.0 + 10 < s.len()) {
        let got: Vec<_> = (k + 8..=k + 10).flat_map(&heard).filter(|v| v.1 < 7).collect();
        let last = launches.iter().rev().find(|l| l.1 == p && l.0 < k).map_or(0, |l| l.0);
        let run = whiffs.iter().any(|&(j, q)| q == p && j < k && j > last);
        let theirs = launches.iter().rev().find(|l| l.0 < k).is_some_and(|l| l.1 & 1 != p & 1);
        if got.is_empty() && (run || !theirs) {
            continue;
        }
        assert!(!run, "whiff at {k}: {got:?} after another whiff since the launch at {last}");
        assert!(got.len() == 1 && got[0].1 == sound::WHIFF_SHOUT && got[0].0 == *bank_of[p].get_or_insert(got[0].0), "whiff at {k}: {got:?}");
        shouted += 1;
    }
    // every call (program 6 key 3/4) is by a player whose partner takes the incoming ball the other side hit
    let mut calls = Vec::new();
    for k in 0..s.len() {
        for (b, prog, key) in heard(k).into_iter().filter(|v| v.1 == 6) {
            let p = bank_of.iter().position(|&x| x == Some(b)).unwrap();
            let call = sound::call_out(p, key == 4);
            assert_eq!((prog, key), (call.program, call.key), "frame {k}");
            let before = launches.iter().rev().find(|l| l.0 < k).unwrap();
            let next = launches.iter().map(|l| (l.0, l.1)).chain(whiffs.iter().copied()).filter(|l| l.0 > k).min().unwrap();
            assert!(before.1 & 1 != p & 1 && next.1 == p ^ 2, "call at {k} by {p}: after {before:?}, before {next:?}");
            calls.push(k);
        }
    }
    eprintln!("{} whiffs ({shouted} shouted), calls at {calls:?}", whiffs.len());
    // each player shouts on their own character's bank
    for (p, b) in bank_of.iter().enumerate() {
        let c = i(s[0].hit, 0x50 + 4 * p);
        assert!(b.is_none_or(|b| banks[b].0.contains(&format!("_vc{c:02}"))), "player {p} (character {c}) on {b:?}");
    }
    // the reaction voices: player, program, key and the frame the sequence started (its key-on frame back)
    let mut reactions = Vec::new();
    for (k, sample) in s.iter().enumerate() {
        for (b, program, key) in heard(k).into_iter().filter(|v| v.1 >= 7) {
            let bank = Bank::parse(&banks[b].1).unwrap();
            let start = sample.vsync - bank.key_ons(program as usize, key as usize).unwrap()[0].frame;
            reactions.push((start, bank_of.iter().position(|&x| x == Some(b)).unwrap(), program, key));
        }
    }
    Some((sure, bank_of.iter().flatten().count(), dives, shouted, calls.len(), reactions))
}

/// The umpire's score calls (slot 5, umpire 4 voice a: `gag_vc04a` at SPU 870656 in slot 5): after each of
/// hits_s05's three points, the two words `sound::score_call` gives, at the ticks `sound::Umpire` plays them (or the
/// frame after: the ring is read once per frame), at the non-positional level; no other umpire word.
#[test]
fn umpire_calls_match_the_game() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let Some((data, court)) = Court::load("hits_s05.bin", &disc) else { return };
        let mut iso = disc.iso();
        let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
        let gaps = exe::Game::new(&cnf, &bin).unwrap().umpire_words(0, 4, 0).0;
        let bank_volume = exe::bank_volumes(&iso.read("SCUS_976.10").unwrap()).unwrap()[5];
        let xb = iso.read("SND/UMP/UV04A.XB0").unwrap();
        let arc = Archive::parse(&xb).unwrap();
        let read = |name: &str| arc.read(arc.entries.iter().find(|e| e.name.replace('\\', "/").ends_with(name)).unwrap()).unwrap();
        let (hd, bd) = (read("gag_vc04a.hd"), read("gag_vc04a.bd"));
        let bank = Bank::parse(&hd).unwrap();
        const AT: u32 = 870656;
        let s = samples(&data, 0x330);
        // umpire key-ons of frame k: program, key, volume L/R
        let heard = |k: usize| -> Vec<(usize, usize, [i16; 2])> {
            let x = &s[k];
            let mut out = Vec::new();
            for c2 in x.cmds.iter().filter(|c| c[0] == 2 && c[3] != 8) {
                let find = |cmd| x.cmds.iter().find(|c| c[0] == cmd && c[1] == c2[1]);
                let (Some(c3), Some(c1)) = (find(3), find(1)) else { continue };
                if !(AT..AT + bd.len() as u32).contains(&c3[2]) {
                    continue;
                }
                let pk = (0..8).flat_map(|p| (0..16).map(move |k| (p, k))).find(|&(p, k)| {
                    bank.key_ons(p, k).into_iter().flatten().any(|e| bank.tone(e.set as usize, e.note).is_some_and(|t| t.adsr() == (c2[2] as u16, c2[3] as u16) && AT + t.sample() as u32 == c3[2]))
                });
                out.push((pk.unwrap().0, pk.unwrap().1, [c1[2] as i16, c1[3] as i16]));
            }
            out
        };
        let points = |k: usize| [u(s[k].hit, 0x68 + 0x24) as i32, u(s[k].hit, 0x68 + 0x28) as i32];
        let (mut umpire, mut want, mut got) = (sound::Umpire::default(), Vec::new(), Vec::new());
        for (k, sample) in s.iter().enumerate().skip(1) {
            if let Some(p) = umpire.step(&gaps) {
                want.push((k, p.program as usize, p.key as usize));
            }
            let (before, now) = (points(k - 1), points(k));
            if now != before && now != [0, 0] {
                let r = sample.rally;
                let score = hst_sim::score::Score {
                    points: now,
                    server: u(sample.hit, 0x68 + 0xc) as i32,
                    tiebreak: r[0x2a] != 0,
                    deuce: r[0x30] != 0,
                    deuce_count: u(r, 0x34) as i32,
                    advantage: r[0x38] != 0,
                    ..Default::default()
                };
                umpire.call(sound::score_call(&score, (now[1] > before[1]) as usize, 10));
            }
            for (p, key, lr) in heard(k) {
                let e = bank.key_ons(p, key).unwrap()[0];
                let (t, set) = (bank.tone(e.set as usize, e.note).unwrap(), bank.set_volume(e.set as usize).unwrap());
                let mut l = Level { seq: { let (angle, dist) = sound::place(sound::CENTRE); sound::stereo(sound::falloff(0x80, dist), angle, &court.stereo).map(|x| x as u32) }, bank: bank_volume, velocity: e.velocity as u32, pan: [0x40; 3], ..Default::default() };
                l.tone(set, t, &court.gain);
                assert_eq!(l.volume(&court.pan), lr, "frame {k}: program {p} key {key}");
                got.push((k, p, key));
            }
        }
        eprintln!("umpire words {got:?}");
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(&want) {
            assert!((g.1, g.2) == (w.1, w.2) && (g.0 == w.0 || g.0 == w.0 + 1), "heard {g:?}, want {w:?}");
        }
        assert_eq!(got.len(), 6);
    }
}

/// The gallery (slot 6, `galsg10a` at its `spu_s05.csv` address) in hits_s05: the smash winner of the first
/// point is applauded (program 0 key 0 from three stands) on the point's tick and cheered (program 10) from 31 ticks
/// on; the two ground-stroke winners are cheered at once. Every cheer has the key, volume, stand and pitch range
/// `sound::Gallery` gives; the cheers go round the stands, 12–40 ticks apart, until the next serve is set up. The
/// stands and gaps are the game's random numbers, so they are checked by rule, not one for one. Each cheer's second
/// key-on, 17–18 ticks on, has its first's pitch and its second note's level at the first's stand; on the Japanese
/// match every cheer's second key-on is heard, and a new cheer can key on in that same frame.
#[test]
fn gallery_matches_the_game() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let rec = court_recording(&disc, "hits_s05.bin");
        let Some((data, court)) = Court::load_on(rec.name, &disc, rec.court) else { return };
        let mut iso = disc.iso();
        let bank_volume = exe::bank_volumes(&iso.read("SCUS_976.10").unwrap()).unwrap()[6];
        let xb = iso.read(&format!("SND/COURT/C_SND{:02}A.XB0", rec.court)).unwrap();
        let arc = Archive::parse(&xb).unwrap();
        let read = |name: &str| arc.read(arc.entries.iter().find(|e| e.name.replace('\\', "/").ends_with(name)).unwrap()).unwrap();
        let (hd, bd) = (read(&format!("galsg{:02}a.hd", rec.court)), read(&format!("galsg{:02}a.bd", rec.court)));
        let bank = Bank::parse(&hd).unwrap();
        const AT: u32 = 1070656;
        let s = samples(&data, 0x330);
        // first key-ons of gallery plays in frame k: program, key, L/R, pitch scale, voice (a tone of program 9 key
        // k + 1 is also program 10 key k: taken as 10)
        let heard = |k: usize| -> Vec<(u8, u8, [i16; 2], u32, u32)> {
            let x = &s[k];
            let mut out = Vec::new();
            for c2 in x.cmds.iter().filter(|c| c[0] == 2 && c[3] != 8) {
                let find = |cmd| x.cmds.iter().find(|c| c[0] == cmd && c[1] == c2[1]);
                let (Some(c3), Some(c1), Some(c4)) = (find(3), find(1), find(4)) else { continue };
                if !(AT..AT + bd.len() as u32).contains(&c3[2]) {
                    continue;
                }
                let first = |p: usize, k: usize| bank.key_ons(p, k).and_then(|e| e.first().copied()).filter(|e| bank.tone(e.set as usize, e.note).is_some_and(|t| t.adsr() == (c2[2] as u16, c2[3] as u16) && AT + t.sample() as u32 == c3[2]));
                if let Some((p, key)) = [10, 0, 1, 5, 6].into_iter().flat_map(|p| (0..8).map(move |k| (p, k))).find(|&(p, k)| first(p, k).is_some()) {
                    out.push((p as u8, key as u8, [c1[2] as i16, c1[3] as i16], c4[3] & 0xffff, c2[1]));
                }
            }
            out
        };
        // the level of note `n` of a play's sequence at sequence volume `seq`
        let note_level = |p: u8, key: u8, n: usize, seq: [u32; 2]| {
            let e = bank.key_ons(p as usize, key as usize).unwrap()[n];
            let (t, set) = (bank.tone(e.set as usize, e.note).unwrap(), bank.set_volume(e.set as usize).unwrap());
            let mut l = Level { seq, bank: bank_volume, velocity: e.velocity as u32, pan: [0x40; 3], ..Default::default() };
            l.tone(set, t, &court.gain);
            l.volume(&court.pan)
        };
        let placed = |volume: i32, angle: i32| sound::stereo(volume, angle, &court.stereo).map(|x| x as u32);
        let level = |p: u8, key: u8, angle: i32, volume: i32| note_level(p, key, 0, placed(volume, angle));
        let points = |k: usize| [u(s[k].hit, 0x68 + 0x24), u(s[k].hit, 0x68 + 0x28)];
        let mut seed = 1u32;
        let mut roll = move || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            seed
        };
        let (mut gallery, mut errors) = (sound::Gallery::default(), 0);
        let japan = disc.release == Release::Japan;
        // from the US match's first point, the Japanese one's first serve
        let start = if japan { (1..s.len()).find(|&k| u(s[k].hit, 0x68 + 0x20) == 1).unwrap() } else { 900 };
        let mut decided: Vec<(usize, Option<u8>)> = Vec::new();
        // per voice: sample, program, key, angle, volume
        type Call = (usize, u8, u8, i32, i32);
        let (mut want, mut got): (Vec<Call>, Vec<Call>) = (Vec::new(), Vec::new());
        // per heard play: its pitch scale, whether its pitch came the frame after, and whether its second key-on
        // has been heard
        let (mut pitch, mut split, mut second): (Vec<u32>, Vec<bool>, Vec<bool>) = (Vec::new(), Vec::new(), Vec::new());
        for k in 1..s.len() {
            if s[k].rally[0] == 0 && s[k - 1].rally[0] == 1 {
                gallery.hush();
            }
            if points(k) != points(k - 1) && !japan {
                // the last hitter's branch (4 smash)
                let branch = s[k].hit[0x20 + 8 * (u(s[k].rally, 8) as usize & 3) + 5];
                gallery.point(sound::reaction(0, false, (branch == 4).then_some(false), &mut errors).unwrap(), &mut roll);
            }
            // the Japanese match's points (not the score's reset after a game, nor those before its first serve): the
            // applause or groan taken from the point's tick, the cheer with it unless groaned
            if points(k) != points(k - 1) && japan && k > start && points(k) != [0, 0] {
                let event = heard(k + 1).iter().find_map(|&(p, ..)| (p <= sound::event::GROAN).then_some(p));
                gallery.point(sound::Reaction { cheer: event != Some(sound::event::GROAN), event, chain: false }, &mut roll);
                decided.push((k, event));
            }
            for (p, angle) in gallery.step(rec.court as u8, rec.players, false, &sound::Watch::default(), &mut roll) {
                want.push((k + 1, p.program, p.key, angle, p.volume));
            }
            // (the second key-on of a cheer, 18 ticks on, is the same tone at the same pitch, its second note's
            // level at the first's bearing; a new cheer can start in that frame too, 17 or 18 ticks after the last)
            let mut first = Vec::new();
            for x in heard(k).into_iter().filter(|_| k > start) {
                let (p, key, lr, scale, _) = x;
                let of = (0..got.len()).find(|&i| !second[i] && (if japan { 17 } else { 18 }..=18).contains(&(k - got[i].0)) && (got[i].1, got[i].2) == (p, key) && pitch[i] == scale);
                match of {
                    Some(i) if bank.key_ons(p as usize, key as usize).unwrap().len() > 1 => {
                        assert_eq!(lr, note_level(p, key, 1, placed(got[i].4, got[i].3)), "frame {k}: second key-on of {:?}", got[i]);
                        second[i] = true;
                    }
                    _ => first.push(x),
                }
            }
            for (p, key, lr, scale, voice) in first {
                let [angle, _, volume] = s[k].play;
                // a Japanese cheer can key on at pitch 1, its pitch set the frame after (the pitch its second key-on
                // takes); some of those at the sequence's own level (unplaced, centred): then it is at the frame's play
                let late = s.get(k + 1).and_then(|n| n.cmds.iter().find(|c| c[0] == 4 && c[1] == voice)).map(|c| c[3] & 0xffff);
                let late = late.filter(|_| japan && p == 10 && scale == 0x1000);
                let scale = late.unwrap_or(scale);
                pitch.push(scale);
                split.push(late.is_some());
                second.push(false);
                if late.is_some() && lr == note_level(p, key, 0, [FULL_SEQ; 2]) {
                    got.push((k, p, key, angle, volume));
                    continue;
                }
                let angle = if p == 0 { [0, 225, 135].into_iter().find(|&a| level(p, key, a, volume) == lr).unwrap() } else { angle };
                // in singles another play can follow the crowd's in its frame (the Japanese match): then it is at a
                // stand, at the cheer's or the crowd's volume
                let stands = [0, 180, 45, 225, 90, 270, 135, 325].into_iter().flat_map(|a| [115, 0x4c].map(|v| (a, v))).filter(|_| japan);
                let (angle, volume) = std::iter::once((angle, volume)).chain(stands).find(|&(a, v)| level(p, key, a, v) == lr).unwrap_or_else(|| panic!("frame {k}: {lr:?} of program {p} key {key} at no stand"));
                if p == 10 {
                    assert!((0xe00..=0x1400).contains(&scale), "frame {k}: pitch {scale:#x}");
                }
                got.push((k, p, key, angle, volume));
            }
        }
        eprintln!("gallery heard {got:?}");
        eprintln!("gallery model {want:?}");
        let set_up = |from: usize, to: usize| (from..to).find(|&k| k < s.len() && s[k].rally[0] == 0 && s[k - 1].rally[0] == 1).unwrap_or(s.len());
        if japan {
            // the first stand, the gaps and the applause's key are the game's random numbers
            eprintln!("points {decided:?}");
            assert!(decided.len() >= 5 && decided.iter().any(|d| d.1 == Some(sound::event::APPLAUSE)) && decided.iter().any(|d| d.1 == Some(sound::event::GROAN)));
            for (i, &(from, event)) in decided.iter().enumerate() {
                let to = decided.get(i + 1).map_or(s.len(), |d| d.0);
                // the applause (keys 0..2) or groan (0..1) from the three stands at once, at the crowd's volume
                let calls: Vec<_> = got.iter().filter(|g| g.0 == from + 1 && g.1 <= 1).collect();
                match event {
                    Some(e) => {
                        assert_eq!(calls.iter().map(|g| g.3).collect::<Vec<_>>(), [0, 225, 135], "{calls:?}");
                        assert!(calls.iter().all(|g| g.1 == e && g.2 == calls[0].2 && g.2 <= 2 - e && g.4 == 0x4c), "{calls:?}");
                    }
                    None => assert!(calls.is_empty()),
                }
                let g: Vec<_> = got.iter().filter(|g| g.1 == 10 && (from..to).contains(&g.0)).collect();
                let w: Vec<_> = want.iter().filter(|w| w.1 == 10 && (from..to).contains(&w.0)).collect();
                if event == Some(sound::event::GROAN) {
                    assert!(g.is_empty(), "{g:?}");
                    continue;
                }
                // the first on time (up to two frames late after the applause), keys as given, at 115
                assert!(g.len() >= 4, "{g:?}");
                assert!((w[0].0..=w[0].0 + if event.is_some() { 2 } else { 0 }).contains(&g[0].0), "{g:?} / {w:?}");
                for (i, x) in g.iter().enumerate() {
                    assert_eq!((x.2, x.4), ([0, 2, 3][i.min(2)], 115), "{x:?}");
                }
                // round the stands (a level can't tell front from back: the next stand gives the same level), 12–40
                // ticks apart (in vsyncs, as the recording dropped frames; the first can come late, as above)
                const STANDS: [i32; 8] = [0, 180, 45, 225, 90, 270, 135, 325];
                let heard_at = |c: &Call, stand: usize| level(c.1, c.2, c.3, c.4) == level(c.1, c.2, STANDS[stand % 8], 115);
                assert!((0..8).any(|first| g.iter().enumerate().all(|(i, c)| heard_at(c, first + i))), "{g:?}");
                for (i, p) in g.windows(2).enumerate() {
                    // a key-on whose pitch came the frame after can be a frame off
                    let at = |c: &Call| got.iter().position(|x| x == c).unwrap();
                    let early = if i == 0 && event.is_some() { 2 } else { 0 } + split[at(p[1])] as u32;
                    assert!((12 - early..=40 + split[at(p[0])] as u32).contains(&(s[p[1].0].vsync - s[p[0].0].vsync)), "{p:?}");
                }
                assert!(g.last().unwrap().0 < set_up(from, to));
            }
            // every cheer's second key-on came
            let missing: Vec<_> = got.iter().zip(&second).filter(|(g, done)| g.1 == 10 && !**done && g.0 + 20 < s.len()).collect();
            assert!(missing.is_empty(), "{missing:?}");
            continue;
        }
        // the applause, as given
        let applause = |v: &Vec<(usize, u8, u8, i32, i32)>| v.iter().filter(|g| g.1 == 0).cloned().collect::<Vec<_>>();
        assert_eq!(applause(&got), applause(&want));
        // the cheers after each point: keys as given, the first on time (two frames late after the applause: the
        // scoreboard's tick 31 takes three vsyncs), then round the stands 12–40 ticks apart at 115
        for (from, to, late) in [(900, 2200, 2), (2200, 3000, 0), (3000, s.len(), 0)] {
            let g: Vec<_> = got.iter().filter(|g| g.1 == 10 && (from..to).contains(&g.0)).collect();
            let w: Vec<_> = want.iter().filter(|w| w.1 == 10 && (from..to).contains(&w.0)).collect();
            assert!(g.len() >= 4, "{g:?}");
            assert_eq!(g[0].0, w[0].0 + late);
            for (i, x) in g.iter().enumerate() {
                assert_eq!((x.2, x.4), ([0, 2, 3][i.min(2)], 115), "{x:?}");
            }
            for p in g.windows(2) {
                let at = |a| [0, 180, 45, 225, 90, 270, 135, 325].iter().position(|&x| x == a).unwrap();
                assert_eq!(at(p[1].3), (at(p[0].3) + 1) % 8, "{p:?}");
                assert!((12..=40).contains(&(p[1].0 - p[0].0)), "{p:?}");
            }
            // none after the next serve is set up
            assert!(g.last().unwrap().0 < (from..to).find(|&k| k < s.len() && s[k].rally[0] == 0 && s[k - 1].rally[0] == 1).unwrap_or(s.len()));
        }
    }
}

/// Every court's four gallery banks (archive A `galsg`, B `galdv`, crowd a/b) have the sequences `sound::Gallery`
/// plays: cheer keys 0/2/3 (1/4/5 on court 5), applause 0..2, groan 0..1, shouts 5 (0..2) and 6 (0..1). The
/// Japanese disc's singles banks (`galsg`) have shout 5 keys 0..1 only, on every court.
#[test]
fn gallery_banks_have_every_call() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let mut iso = disc.iso();
        for n in 1..=11 {
            for (xb, set) in [('A', "sg"), ('B', "dv")] {
                let data = iso.read(&format!("SND/COURT/C_SND{n:02}{xb}.XB0")).unwrap();
                let arc = Archive::parse(&data).unwrap();
                for crowd in ['a', 'b'] {
                    let name = format!("data/sound/VOICE/GALLERY/gal{set}{n:02}{crowd}.hd");
                    let e = arc.entries.iter().find(|e| e.name.replace('\\', "/").ends_with(&name)).unwrap();
                    let hd = arc.read(e).unwrap();
                    let bank = Bank::parse(&hd).unwrap();
                    let cheer = if n == 5 { [1, 4, 5] } else { [0, 2, 3] };
                    let calls = cheer.map(|k| (10, k)).into_iter().chain([(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (5, 0), (5, 1), (5, 2), (6, 0), (6, 1)]);
                    for (p, k) in calls {
                        let lacks = !GALLERY.contains(&disc.release) && set == "sg" && (p, k) == (5, 2);
                        assert_eq!(bank.key_ons(p, k).is_some_and(|e| !e.is_empty()), !lacks, "{name}: program {p} key {k}");
                    }
                }
            }
        }
    }
}

/// The change-ends tune (N3g): in hits_s04 (`jig_00` at its `spu_s04.csv` address) the game jingle (program 0 key 1)
/// keys on at the scoreboard's cue and, after its last note, the change-ends phase plays program 0 key 0, a tune of
/// its own, 148 frames later. Every jingle key-on's sample is a tone of the key playing then.
#[test]
fn change_ends_tune_matches_the_game() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let mut iso = disc.iso();
        let Ok(data) = fixture::read(format!("{root}/fixtures/hits_s04.bin")) else {
            return fixture::skip(format_args!("recording or disc missing, skipped"));
        };
        let xb = iso.read("SND/JGL/JIG_00.XB").unwrap();
        let arc = Archive::parse(&xb).unwrap();
        let read = |name: &str| arc.read(arc.entries.iter().find(|e| e.name.replace('\\', "/").ends_with(name)).unwrap()).unwrap();
        let (hd, bd) = (read("jig_00.hd"), read("jig_00.bd"));
        let bank = Bank::parse(&hd).unwrap();
        const AT: u32 = 1687360;
        let samples_of = |key| -> Vec<u32> {
            bank.key_ons(0, key).unwrap().into_iter().filter_map(|e| bank.tone(e.set as usize, e.note)).map(|t| AT + t.sample() as u32).collect()
        };
        let (game, ends) = (samples_of(1), samples_of(0));
        let keyed: Vec<(usize, u32)> = samples(&data, 0x330)
            .iter()
            .enumerate()
            .flat_map(|(k, x)| x.cmds.iter().filter(|c| c[0] == 3 && (AT..AT + bd.len() as u32).contains(&c[2])).map(move |c| (k, c[2])))
            .collect();
        let first = keyed[0].0;
        let tune = keyed.iter().find(|&&(_, a)| ends.contains(&a) && !game.contains(&a)).unwrap().0;
        eprintln!("game jingle at {first}, change-ends tune at {tune}");
        assert_eq!(tune - first, 148);
        for &(k, a) in &keyed {
            assert!(if k < tune { game.contains(&a) } else { ends.contains(&a) }, "frame {k}: sample {a}");
        }
    }
}

/// The match-end ceremony's gallery: the won side's ovation (program 3 from three stands) 0x8c ticks in, a cheer
/// (7 key 0) 60 later, another (7 key 1) 60 after that; the lost side's groan (4) at once and a sigh (8) 120 later.
#[test]
fn gallery_match_end() {
    let mut rng = hst_sim::rng::Mt::new(5);
    let mut roll = || rng.next();
    for (event, due) in [(3u8, vec![(0x8c, 3, 0), (0x8c + 60, 7, 0), (0x8c + 120, 7, 1)]), (4, vec![(1, 4, 0), (121, 8, 0)])] {
        let mut g = sound::Gallery::default();
        g.point(sound::Reaction { cheer: false, event: Some(event), chain: true }, &mut roll);
        let mut got: Vec<(i32, u8, u8)> = Vec::new();
        for t in 1..400 {
            for (p, _) in g.step(8, 4, false, &sound::Watch::default(), &mut roll) {
                if p.program != 10 && !got.iter().any(|&(at, ..)| at == t) {
                    got.push((t, p.program, p.key));
                }
            }
        }
        assert_eq!(got, due, "event {event}");
    }
}

/// The applause shouts (program 5) take turns: keys 0, 1, 2, 0, … from the US crowd, singles or doubles, and from
/// the Japanese doubles crowd; keys 0, 1, 0, … from the Japanese singles crowd, whose banks have no key 2 (B1121:
/// the Japanese game, its shout poked over and over in a singles match, plays keys 0 and 1 in turn).
#[test]
fn applause_shouts_take_turns() {
    let mut rng = hst_sim::rng::Mt::new(5);
    let mut roll = || rng.next();
    for (build, players, keys) in [(hst_sim::build::Build::Us, 2, [0, 1, 2, 0, 1]), (hst_sim::build::Build::Us, 4, [0, 1, 2, 0, 1]), (hst_sim::build::Build::Japan, 4, [0, 1, 2, 0, 1]), (hst_sim::build::Build::Japan, 2, [0, 1, 0, 1, 0])] {
        let mut g = sound::Gallery::default();
        g.build = build;
        let mut got = Vec::new();
        for _ in 0..keys.len() {
            g.point(sound::Reaction { cheer: false, event: Some(sound::event::APPLAUSE), chain: true }, &mut roll);
            for _ in 0..300 {
                got.extend(g.step(8, players, false, &sound::Watch::default(), &mut roll).into_iter().filter(|(p, _)| p.program == sound::event::APPLAUSE_SHOUT).map(|(p, _)| p.key));
            }
        }
        assert_eq!(got, keys, "{build:?} with {players} players");
    }
}

/// B678: a counting stand-in for the court generator: every draw returns `n << 16` for the next `n` (so the stand is
/// `n & 7`) and the draws are counted.
fn counted(draws: &std::cell::Cell<u32>) -> impl FnMut() -> u32 + '_ {
    move || {
        let n = draws.get();
        draws.set(n + 1);
        n << 16
    }
}

const NEAR: sound::Watch = sound::Watch { hits: 0, hitter: true, near: Some(true) };

/// B678: "This is it!" (program 9 at the applause's volume) plays only on courts 1, 4 and 6, with two or more players, once a
/// point is placed and its player is near; its one draw picks the stand (the draw's bits 16–18 into `STANDS`).
#[test]
fn this_is_it_courts_and_stand() {
    for court in 0..12u8 {
        for players in [1, 2, 4] {
            let draws = std::cell::Cell::new(5);
            let mut g = sound::Gallery::default();
            let out = g.step(court, players, false, &NEAR, &mut counted(&draws));
            let says = [1, 4, 6].contains(&court) && players >= 2;
            assert_eq!(out.len(), says as usize, "court {court}, {players} players");
            assert_eq!(draws.get(), 5 + says as u32, "court {court}: one draw only when it plays");
            if let Some((p, angle)) = out.first() {
                assert_eq!((p.slot, p.program, p.key, p.volume, p.speed), (6, sound::THIS_IS_IT, 0, 0x4c, 1.0));
                // draw 5: stand 5 of [0, 180, 45, 225, 90, 270, 135, 325]
                assert_eq!(*angle, 270);
            }
        }
    }
    // no point placed (or none of the original's): nothing, no draw
    let draws = std::cell::Cell::new(0);
    let mut g = sound::Gallery::default();
    assert!(g.step(4, 2, false, &sound::Watch { near: None, ..NEAR }, &mut counted(&draws)).is_empty());
    assert_eq!(draws.get(), 0);
}

/// B678: the check is once a shot. The flag is set by the first tick a point is placed, before the distance test,
/// so a player only getting near later is no line; a new hit clears it after that tick's check (the hit's own
/// tick still sees the old flag); a change of the hit count with no hitter does not. The keys take turns 0, 1, 0
/// (B702: the original's first line of a match is key 0, recorded in PCSX2).
#[test]
fn this_is_it_once_a_shot() {
    let draws = std::cell::Cell::new(0);
    let mut roll = counted(&draws);
    let mut g = sound::Gallery::default();
    let far = sound::Watch { near: Some(false), ..NEAR };
    let keys = |out: Vec<(sound::Play, i32)>| out.iter().map(|(p, _)| p.key).collect::<Vec<_>>();
    // shot 1: far on the first tick with a point, near after: no line
    assert!(g.step(4, 2, false, &far, &mut roll).is_empty());
    assert!(g.step(4, 2, false, &NEAR, &mut roll).is_empty());
    assert_eq!(draws.get(), 0);
    // shot 2 hit this tick: the old flag still holds; from the next tick, the line (key 0), then no more
    let hit2 = sound::Watch { hits: 2, ..NEAR };
    assert!(g.step(4, 2, false, &hit2, &mut roll).is_empty());
    assert_eq!(keys(g.step(4, 2, false, &hit2, &mut roll)), [0]);
    assert!(g.step(4, 2, false, &hit2, &mut roll).is_empty());
    // the count changing with no hitter (a new point's reset) clears nothing
    assert!(g.step(4, 2, false, &sound::Watch { hits: 0, hitter: false, near: Some(true) }, &mut roll).is_empty());
    // shots 3 and 4: keys 1, then 0
    for (hits, key) in [(3, 1), (4, 0)] {
        let w = sound::Watch { hits, ..NEAR };
        assert!(g.step(4, 2, false, &w, &mut roll).is_empty());
        assert_eq!(keys(g.step(4, 2, false, &w, &mut roll)), [key]);
    }
    assert_eq!(draws.get(), 3);
}

/// B678: while the line sounds (its take's length in ticks) a pending applause is dropped at once, and a tick with
/// a reaction pending or the line sounding leaves the check for later; the after-match cheer waits for it instead.
#[test]
fn this_is_it_sounding() {
    let draws = std::cell::Cell::new(0);
    let mut roll = counted(&draws);
    let applause = sound::Reaction { cheer: false, event: Some(sound::event::APPLAUSE), chain: false };
    // the line sounds 10 ticks; an applause decided on its 5th tick is never heard
    let mut g = sound::Gallery::default();
    g.lengths([10, 20], [0, 0]);
    assert_eq!(g.step(4, 2, false, &NEAR, &mut roll).len(), 1);
    for _ in 0..3 {
        g.step(4, 2, false, &NEAR, &mut roll);
    }
    g.point(applause, &mut roll);
    for t in 0..200 {
        assert!(g.step(4, 2, false, &NEAR, &mut roll).is_empty(), "tick {t}");
    }
    // a pending applause (wait 1, due next tick) keeps the check off; the applause plays, then the line
    let mut g = sound::Gallery::default();
    g.point(applause, &mut roll);
    let out = g.step(4, 2, false, &NEAR, &mut roll);
    assert_eq!(out.iter().map(|(p, _)| p.program).collect::<Vec<_>>(), [0, 0, 0]);
    assert_eq!(g.step(4, 2, false, &NEAR, &mut roll).iter().map(|(p, _)| p.program).collect::<Vec<_>>(), [sound::THIS_IS_IT]);
    // the line sounding for 30 ticks: the check waits too (a new shot on the line's 1st tick gets its line at 31)
    let mut g = sound::Gallery::default();
    g.lengths([30, 0], [0, 0]);
    let mut at = vec![];
    for t in 0..40 {
        let w = sound::Watch { hits: 1 + (t > 0) as i32, ..NEAR };
        if !g.step(4, 2, false, &w, &mut roll).is_empty() {
            at.push(t);
        }
    }
    assert_eq!(at, [0, 30]);
    // the ovation (program 3) sounds 300 ticks: the chained cheer (7 key 0, 60 later without it) waits for its end,
    // its count down held till then
    let mut g = sound::Gallery::default();
    g.lengths([0, 0], [300, 0]);
    g.point(sound::Reaction { cheer: false, event: Some(sound::event::WON), chain: true }, &mut roll);
    let mut got = vec![];
    for t in 1..600 {
        for (p, _) in g.step(8, 4, false, &sound::Watch::default(), &mut roll) {
            if !got.iter().any(|&(at, _)| at == t) {
                got.push((t, p.program));
            }
        }
    }
    assert_eq!(got, [(0x8c, 3), (0x8c + 359, 7), (0x8c + 419, 7)]);
}


/// B598: the net's sound, from four recordings of slot 5 with the live ball's velocity overwritten once (as B85's,
/// `tools/record_sound.py 5 300 fixtures/net_sound_<name>.bin vel=…`, the velocities in the 2026-10-07-n3-audio
/// journal): off the cord and over (the net mesh, key 2), a serve off the cord (key 2), low into the net's top band
/// (material 26, key 1) and off the post (material 22: no sound). Every net play `sound::Bounces` gives keyed its
/// program 2 key at the contact point this frame or the next, L/R bit-exact and on the key's own pitch (root and note
/// of the pitch command), and the game keyed the net's sample nowhere else.
#[test]
fn net_sounds_match_the_game() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let mut iso = disc.iso();
        let materials = hst_sim::court::materials(&exe::Game::new(&iso.read("SYSTEM.CNF").unwrap(), &iso.read("ZZBIN/GAME.BIN").unwrap()).unwrap());
        let mut keys = Vec::new();
        for (name, want) in [("cord_over3", Some(2)), ("serve_let", Some(2)), ("net_low", Some(1)), ("post_back", None)] {
            let Some((data, court)) = Court::load(&format!("net_sound_{name}.bin"), &disc) else { return };
            let s = samples(&data, 0);
            let bank = Bank::parse(&court.hd).unwrap();
            // the net's keys (program 2 keys 1 and 2) share one tone; the pitch command's top half says which (root, note)
            let tones = |key: usize| bank.key_ons(2, key).into_iter().flatten().filter_map(|e| Some((bank.tone(e.set as usize, e.note)?, e.note))).collect::<Vec<_>>();
            let net = tones(2)[0].0;
            let pitch = |key: usize| tones(key).iter().map(|&(t, note)| (t.raw[2] as u32) << 8 | note as u32).next().unwrap();
            let net_keyed = |x: &Sample| x.cmds.iter().filter(|c| c[0] == 2 && c[3] != 8).filter_map(|c2| {
                let c3 = x.cmds.iter().find(|c| c[0] == 3 && c[1] == c2[1])?;
                let c4 = x.cmds.iter().find(|c| c[0] == 4 && c[1] == c2[1])?;
                ((c2[2] as u16, c2[3] as u16) == net.adsr() && c3[2] == court.base + net.sample() as u32).then_some(c4[2] >> 16)
            }).collect::<Vec<_>>();
            let heard: Vec<(usize, u32)> = (0..s.len()).flat_map(|k| net_keyed(&s[k]).into_iter().map(move |p| (k, p))).collect();
            let mut bounces = Bounces::default();
            let mut ours = Vec::new();
            for k in 1..s.len() - 1 {
                let n = u(s[k].ball, 0x224) as i32;
                let at = |n: i32| (n as usize - 1) * 0x50;
                let bounce = (n != u(s[k - 1].ball, 0x224) as i32 && n > 0).then(|| (n, &materials[s[k].contacts[at(n) + 0x40] as usize]));
                for pl in bounces.frame(bounce, None).into_iter().filter(|pl| pl.key != 0) {
                    let n = bounce.unwrap().0;
                    let pos = std::array::from_fn(|j| f32::from_bits(u(s[k].contacts, at(n) + 0x10 + 4 * j)));
                    let (angle, dist) = sound::place(pos);
                    let play = [angle, dist, sound::falloff(pl.volume, dist)];
                    let window: Vec<Key> = (k..=k + 1).flat_map(|j| court.keyed(&s[j], Some(&s[j + 1]))).collect();
                    assert!(window.iter().any(|w| court.gives(w, play, [(2, pl.key as usize)])), "{name} frame {k}: {pl:?} {play:?} not keyed");
                    assert!(heard.iter().any(|&(j, p)| (k..=k + 1).contains(&j) && p == pitch(pl.key as usize)), "{name} frame {k}: key {} not at its pitch", pl.key);
                    ours.push(pl.key);
                }
            }
            assert_eq!(ours.len(), heard.len(), "{name}: net plays {ours:?}, the game's {heard:x?}");
            assert_eq!(ours.first().copied(), want, "{name}");
            keys.extend(ours);
        }
        eprintln!("net plays {keys:?}");
    }
}
