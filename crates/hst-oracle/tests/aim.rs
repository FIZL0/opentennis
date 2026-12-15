//! The aim from its base point (`hst_sim::shot::aim_from` / `aim`) against the program's own routine, through the
//! oracle, on every disc whose program has the routine named (`research/oracle.txt`): the Japanese one (task
//! M163a1a1) and the European one (B1110), from a RAM image of a bot match on that disc (`common::match_ram`).

mod common;

use common::{match_ram, on_every_disc};
use hst_data::exe::Release;
use hst_data::fixture::Disc;
use hst_oracle::{F, addr, known, known::bits};
use hst_sim::build::Build;

fn rng(seed: &mut u64) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 32) as u32
}
fn uni(seed: &mut u64, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * (rng(seed) as f32 / u32::MAX as f32)
}
/// An integer in lo..hi.
fn int(seed: &mut u64, lo: i32, hi: i32) -> i32 {
    lo + (rng(seed) % (hi - lo) as u32) as i32
}

/// Where a release's aim routine reads and writes: the player record's fields and the match globals.
#[allow(non_snake_case)]
struct Fields {
    END: u32,
    CON: u32,       // stroke, volley, serve (i32 degrees)
    BODY: u32,      // stroke, volley (%)
    RISING: u32,
    UNDER: u32,
    LAST_SHOT: u32, // → hitter +0x1b0, branch +0x1b4, kind +0x1b8, sweet +0x1bc
    BRANCH: u32,
    NUDGE: u32,
    HELD: u32,
    KIND: u32,      // 1 topspin, 2 slice, 8 flat, 4 lob, 0x10 drop
    FROM: u32,      // x, y, z
    HEIGHT: u32,
    FLAGS: u32,     // 4: a body shot
    OFFSET: u32,
    COUNT: u32,     // player count (global)
    SHOTS: u32,     // shots this rally (global)
}

/// The Japanese program's (M163a1a1).
const JP_FIELDS: Fields = Fields {
    END: 0x12b0,
    CON: 0x1300,
    BODY: 0x130c,
    RISING: 0x1314,
    UNDER: 0x1380,
    LAST_SHOT: 0x13cc,
    BRANCH: 0x3c31,
    NUDGE: 0x3c44,
    HELD: 0x3c4c,
    KIND: 0x3c54,
    FROM: 0x3c60,
    HEIGHT: 0x3ca4,
    FLAGS: 0x3cb0,
    OFFSET: 0x3d00,
    COUNT: 0x4248a4,
    SHOTS: 0x424960,
};

/// The European program's: the US player record, its own globals (B1110).
const EU_FIELDS: Fields = Fields {
    END: 0x12b0,
    CON: 0x1304,
    BODY: 0x1310,
    RISING: 0x1318,
    UNDER: 0x13b4,
    LAST_SHOT: 0x1400,
    BRANCH: 0x3ec1,
    NUDGE: 0x3ed4,
    HELD: 0x3edc,
    KIND: 0x3ee4,
    FROM: 0x3ef0,
    HEIGHT: 0x3f44,
    FLAGS: 0x3f50,
    OFFSET: 0x3fa0,
    COUNT: 0x437e24,
    SHOTS: 0x437ee0,
};

/// The aim from its base point against the program's own routine, per release. The Japanese one (its own routine
/// from the base point on, with the deep button, the drop's halving and the centred stick's nudge and the plain
/// smash's held depth) against `shot::aim_from` and `shot::aim` with `Build::Japan`, over 20k hitters, sticks and
/// incoming shots: smashes over the whole court depth (the 6.4..11.885 narrowing by 0.3), ground slices and lobs (no
/// 90° widest angle), body shots, rising balls, incoming slices; the US rules must miss it often. The European one
/// (the US rules) against `Build::Europe` over the same inputs; the Japanese rules must miss it often. The US aim has
/// no routine in the oracle (it is proven against recordings: hst-sim's tests/aim.rs).
#[test]
fn aim_from_like_the_program() {
    on_every_disc(aim_from_like_the_program_on);
}

fn aim_from_like_the_program_on(disc: &Disc) {
    use hst_sim::lines::sideline;
    use hst_sim::shot::{AimStats, Hitter, aim, aim_from, branch, kind};
    // the routine, where it reads, the rules it follows and the other rules it must tell apart from
    let (routine, fields, rules, other) = match disc.release {
        Release::Japan => ("jp_aim_from", JP_FIELDS, Build::Japan, Build::Us),
        Release::Europe => ("eu_aim_from", EU_FIELDS, Build::Europe, Build::Japan),
        Release::Us => return eprintln!("skipped on {}: its aim routine isn't in the oracle", disc.name()),
    };
    let Fields { END, CON, BODY, RISING, UNDER, LAST_SHOT, BRANCH, NUDGE, HELD, KIND, FROM, HEIGHT, FLAGS, OFFSET, COUNT: count, SHOTS: shots } = fields;
    let Some(mut ee) = match_ram(disc, "s03.bin") else { return };
    let f = addr(routine);
    let (pl, last, out, base_at, stick_at) = (0x01d0_0000u32, 0x01d0_8000u32, 0x01d0_9000u32, 0x01d0_9010u32, 0x01d0_9020u32);
    let code = [1u32, 2, 8, 4, 0x10]; // our kinds 0..4 as the game's
    let (mut seed, n) = (0x9e37_79b9_7f4a_7c15u64, 20_000);
    let mut known = known(&format!("aim_from-{}", disc.name()));
    let (mut other_differs, mut narrowed, mut wide, mut incoming_n, mut nudges, mut helds) = (0, 0, 0, 0, 0, 0);
    for o in (0..0x4000).step_by(16) {
        ee.write(pl + o, 16, 0);
    }
    for case in 0..n {
        let s = &mut seed;
        let end = if rng(s) & 1 == 0 { 1.0f32 } else { -1.0 };
        let b = (rng(s) % 5) as u8;
        // smashes and ground slices/lobs (the two Japanese differences) take half the cases
        let k = match rng(s) % 4 {
            0 => kind::SLICE,
            1 => kind::LOB,
            _ => (rng(s) % 5) as i32,
        };
        let b = if case % 3 == 0 { branch::SMASH } else if case % 3 == 1 { branch::GROUND } else { b };
        let offset = int(s, 0, 25) - 12;
        let body = rng(s).is_multiple_of(4);
        let from = [uni(s, -5.0, 5.0), -end * uni(s, 0.3, 14.0)];
        let height = uni(s, 0.0, 2.2);
        let four = rng(s) & 1 == 0;
        let button = rng(s).is_multiple_of(10);
        let stats = AimStats {
            con: [int(s, 10, 60), int(s, 10, 60), int(s, 10, 60)],
            body: [int(s, 0, 100), int(s, 0, 100)],
            rising: int(s, 0, 100),
            under: uni(s, 0.3, 1.2),
            build: rules,
        };
        let stick = match rng(s) % 4 {
            0 => [[1.0, -1.0], [-1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [0.0, -1.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, 0.0]][rng(s) as usize % 9],
            1 => [0.0, uni(s, -1.0, 1.0)],
            _ => [uni(s, -1.0, 1.0), uni(s, -1.0, 1.0)],
        };
        // the last shot: a rally slice off another player sometimes, struck sweet or not
        let (shot_branch, shot_kind, sweet) = (int(s, 0, 5), int(s, 0, 5), rng(s) & 1 != 0);
        let rally_on = !rng(s).is_multiple_of(3);
        let incoming = (rally_on && shot_branch < 4 && shot_kind == kind::SLICE).then_some(sweet);
        incoming_n += incoming.is_some() as usize;
        let h = Hitter { end, branch: b, kind: k, offset, body, from, height };
        // base, width and half as the rally aim makes them; serves (branch 0) take the same core
        let drop = branch::rally(b) && k == kind::DROP;
        let sweet_hit = b != branch::DIVE && !body && offset.abs() < 2;
        let (long, near) = if drop { (9.885f32, 2.0f32) } else { (8.885, 3.0) };
        let long = if sweet_hit { long } else { long - if branch::rally(b) && k == kind::LOB { 0.5 } else { 1.0 } };
        let half = long / 2.0;
        let base = [0.0f32, (near + half) * end];
        let width = if sweet_hit { sideline(four) } else { sideline(four) - 0.5 };

        // the Japanese routine's inputs
        ee.set_f32(pl + END, end);
        for (i, c) in stats.con.iter().enumerate() {
            ee.set_u32(pl + CON + 4 * i as u32, *c as u32);
        }
        ee.set_u32(pl + BODY, stats.body[0] as u32);
        ee.set_u32(pl + BODY + 4, stats.body[1] as u32);
        ee.set_u32(pl + RISING, stats.rising as u32);
        ee.set_f32(pl + UNDER, stats.under);
        ee.set_u32(pl + LAST_SHOT, last);
        ee.write(pl + BRANCH, 1, b as u128);
        ee.set_u32(pl + KIND, code[k as usize]);
        ee.set_f32(pl + FROM, from[0]);
        ee.set_f32(pl + FROM + 8, from[1]);
        ee.set_f32(pl + HEIGHT, height);
        ee.set_u32(pl + FLAGS, if body { 4 } else { 0 });
        ee.set_u32(pl + OFFSET, offset as u32);
        ee.set_u32(last + 0x1b0, 1);
        ee.set_u32(last + 0x1b4, shot_branch as u32);
        ee.set_u32(last + 0x1b8, shot_kind as u32);
        ee.write(last + 0x1bc, 1, sweet as u128);
        ee.set_u32(count, if four { 4 } else { 2 });
        ee.set_u32(shots, if rally_on { 1 + rng(s) % 6 } else { 0 });
        for (i, v) in [base[0], 0.0, base[1], 0.0].iter().enumerate() {
            ee.set_f32(base_at + 4 * i as u32, *v);
        }
        for (i, v) in [stick[0], 0.0, stick[1], 0.0].iter().enumerate() {
            ee.set_f32(stick_at + 4 * i as u32, *v);
        }
        let game = || {
            ee.call(f, &[out as u64, pl as u64, base_at as u64, stick_at as u64, button as u64, drop as u64], &[width, half], 400_000);
            bits([ee.f32_at(out), ee.f32_at(out + 8)])
        };
        let got = aim_from(&h, &stats, stick, four, button, incoming, base, width, half);
        let what = || format!("{h:?} {stats:?} stick {stick:?} four {four} button {button} incoming {incoming:?}");
        let want = known.check(bits([got[0], got[2]]), game, what);
        let o = aim_from(&h, &AimStats { build: other, ..stats }, stick, four, button, incoming, base, width, half);
        other_differs += (bits([o[0], o[2]]) != want) as usize;
        narrowed += (b == branch::SMASH && k != kind::LOB && offset.abs() > 1 && from[1].abs() > 6.4) as usize;
        wide += (incoming.is_none() && (b == branch::GROUND && (k == kind::SLICE || k == kind::LOB) || branch::rally(b) && k == kind::LOB)) as usize;
        // the rally aim's extras: the centred stick's nudge and the plain smash's held depth. The nudge's two coins
        // are the game's RNG: hashed with coins of our own (from the case number), and in a full run compared
        // against the game with its coins (read back from the nudge it gave)
        if b != branch::SERVE {
            let mut coins = [case >> 2 & 1, case >> 3 & 1].into_iter().map(|c| (c as u32) << 16);
            let a = aim(&h, &stats, stick, four, button, incoming, &mut || coins.next().unwrap_or(0));
            known.record(&(a.nudge, F(a.held), bits([a.target[0], a.target[2]])));
            let (mut nudge, mut held) = (a.nudge, a.held);
            if known.full() {
                (nudge, held) = (ee.i32_at(pl + NUDGE), ee.f32_at(pl + HELD));
                let mut coins = [(nudge.abs() == 5) as u32, (nudge > 0) as u32].into_iter().map(|c| c << 16);
                let a = aim(&h, &stats, stick, four, button, incoming, &mut || coins.next().unwrap_or(0));
                let port = (a.nudge, F(a.held), bits([a.target[0], a.target[2]]));
                if port != (nudge, F(held), want) {
                    known.differ(format!("{h:?} stick {stick:?}: nudge/held/target {port:?} vs game {:?}", (nudge, F(held), want)));
                }
            }
            nudges += (nudge != 0) as usize;
            helds += (held != 0.0) as usize;
        }
    }
    eprintln!("{n} aims: {narrowed} smashes in the 6.4..11.885 band, {wide} slices/lobs the US rules widen to 90°, {incoming_n} off incoming slices, {nudges} nudged, {helds} held; the {other:?} rules miss {other_differs}");
    known.finish();
    assert!(other_differs > n / 20, "the {other:?} rules matched the {rules:?} aim almost everywhere ({other_differs})");
    assert!(narrowed > 1000 && wide > 1000 && incoming_n > 1000 && nudges > 100 && helds > 100);
}
