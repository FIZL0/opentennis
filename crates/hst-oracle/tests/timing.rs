//! The timing tables' setup (`hst_sim::swing::timing`, `hst_sim::serve::timing`) against the program's own routine,
//! through the oracle, on every disc whose program has it named (`research/oracle.txt`): the Japanese one (task
//! M163a1a1) and the European one (B1110), from a RAM image of a bot match on that disc (`common::match_ram`).

mod common;

use common::{match_ram, on_every_disc};
use hst_data::exe::Release;
use hst_data::fixture::Disc;
use hst_oracle::{addr, known};

fn rng(seed: &mut u64) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 32) as u32
}
/// An integer in lo..hi.
fn int(seed: &mut u64, lo: i32, hi: i32) -> i32 {
    lo + (rng(seed) % (hi - lo) as u32) as i32
}

/// The disc's 14 `TParam.csv` rows as the app reads them (the Japanese ones widened to the US layout).
fn tparam(disc: &Disc) -> Option<Vec<String>> {
    use hst_data::xb::Archive;
    let mut iso = disc.iso();
    let data = iso.read("PCDATA/PCDATA.XB").ok()?;
    let arc = Archive::parse(&data).ok()?;
    let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("tparam.csv"))?;
    let csv = String::from_utf8_lossy(&arc.read(e).ok()?).into_owned();
    Some((0..14).map(|n| csv.lines().find(|l| l.starts_with(&format!("{n},"))).unwrap().to_owned()).collect())
}

/// The timing tables' setup against the program's own, per release. The Japanese one (its one setup, which every serve grades with) against the app's serve tables for
/// both tosses (`serve::timing` over the rally counts the Japanese rows are widened with) and the rally table
/// (`swing::timing`): grades, length and depth bias, for the disc's 14 characters and 10k random counts. The European ones
/// (a rally setup and one per toss): `timing_tables_by_toss_on`. The US setups have no routine in the oracle (the US
/// tables are proven against recordings: hst-sim's tests/timing.rs and tests/serve.rs).
#[test]
fn timing_tables_like_the_program() {
    on_every_disc(timing_tables_like_the_program_on);
}

fn timing_tables_like_the_program_on(disc: &Disc) {
    use hst_sim::player::ReachStats;
    use hst_sim::{serve, swing};
    // the setup routine and the memset it calls
    let (setup, memset) = match disc.release {
        Release::Japan => ("jp_timing_tables", "jp_memset"),
        Release::Europe => return timing_tables_by_toss_on(disc),
        _ => return eprintln!("skipped on {}: its timing-table setup isn't in the oracle", disc.name()),
    };
    let Some(mut ee) = match_ram(disc, "s03.bin") else { return };
    let Some(rows) = tparam(disc) else { return };
    let f = addr(setup);
    // its two memsets clear the tables only (zeroed below): the interpreter lacks memset's halfword splat (pcpyh)
    let memset = addr(memset);
    ee.set_u32(memset, 0x03e0_0008); // jr ra
    ee.set_u32(memset + 4, 0);
    let pl = 0x01d0_0000u32;
    let (after_at, before_at, grades_at, len_at, bias_at) = (0x1318u32, 0x1324u32, 0x14e0u32, 0x151cu32, 0x13f0u32);
    let mut seed = 0x0123_4567_89ab_cdefu64;
    // rally counts after/before, the serve's after/before
    type Counts = ([i32; 3], [i32; 3], [i32; 3], [i32; 3]);
    let mut cases: Vec<Counts> = rows
        .iter()
        .map(|r| {
            let s = ReachStats::from_tparam(r);
            let cell = |i: usize| -> [i32; 3] {
                let v: Vec<i32> = r.split(',').nth(i).unwrap().split('/').map(|v| v.trim().parse().unwrap()).collect();
                [v[0], v[1], v[2]]
            };
            // the widened row's strong and weak toss counts are the rally ones
            assert_eq!((cell(30), cell(31), cell(32), cell(33)), (cell(28), cell(29), cell(28), cell(29)), "{r}");
            (s.after, s.before, cell(30), cell(31))
        })
        .collect();
    for _ in 0..10_000 {
        let s = &mut seed;
        let after = [int(s, 0, 7), int(s, 0, 7), int(s, 0, 7)];
        let before = [int(s, 0, 7), int(s, 0, 7), int(s, 0, 7)];
        cases.push((after, before, after, before));
    }
    let mut known = known(&format!("timing_tables-{}", disc.name()));
    for (after, before, toss_after, toss_before) in &cases {
        let stroke = swing::timing(*after, *before);
        let toss = serve::timing(*toss_after, *toss_before, &stroke);
        let game = || {
            for o in (0..0x240).step_by(16) {
                ee.write(pl + 0x1300 + o, 16, 0);
            }
            for i in 0..3 {
                ee.set_u32(pl + after_at + 4 * i as u32, after[i] as u32);
                ee.set_u32(pl + before_at + 4 * i as u32, before[i] as u32);
            }
            ee.call(f, &[pl as u64], &[], 200_000);
            let len = ee.i32_at(pl + len_at) as usize;
            let want: (Vec<u8>, Vec<i32>) = ((0..len).map(|k| ee.u8_at(pl + grades_at + k as u32)).collect(), (0..len).map(|k| ee.i32_at(pl + bias_at + 4 * k as u32)).collect());
            (want.clone(), want)
        };
        known.check((stroke, toss), game, || format!("{}: {after:?}/{before:?} (rally, serve)", disc.name()));
    }
    known.finish();
}

/// One timing table the program's setup leaves in the player record: grades (bytes), length, depth bias (words).
struct Table {
    grades: u32,
    len: u32,
    bias: u32,
}

impl Table {
    fn read(&self, ee: &hst_oracle::Ee, pl: u32) -> (Vec<u8>, Vec<i32>) {
        let len = ee.i32_at(pl + self.len) as u32;
        ((0..len).map(|k| ee.u8_at(pl + self.grades + k)).collect(), (0..len).map(|k| ee.i32_at(pl + self.bias + 4 * k)).collect())
    }
}

/// The European program's setups (the US ones): the rally table (`swing::timing`) from the rally counts, then each
/// toss's serve table (`serve::timing`, which takes the rally table's first frames when their leading no-hit runs
/// differ) from its own counts, for the disc's 14 characters and 10k random counts.
fn timing_tables_by_toss_on(disc: &Disc) {
    use hst_sim::player::ReachStats;
    use hst_sim::{serve, swing};
    let Some(mut ee) = match_ram(disc, "s03.bin") else { return };
    let Some(rows) = tparam(disc) else { return };
    let setups = [addr("eu_timing_tables"), addr("eu_toss1_timing_tables"), addr("eu_toss2_timing_tables")];
    // as in the Japanese test: the memsets clear the tables only (zeroed below)
    let memset = addr("eu_memset");
    ee.set_u32(memset, 0x03e0_0008); // jr ra
    ee.set_u32(memset + 4, 0);
    let pl = 0x01d0_0000u32;
    // counts (after, then before 12 bytes on) and the table each setup builds: rally, toss 1, toss 2
    let counts = [0x131cu32, 0x1334, 0x134c];
    let tables = [
        Table { grades: 0x1510, len: 0x154c, bias: 0x1420 },
        Table { grades: 0x1644, len: 0x1680, bias: 0x1554 },
        Table { grades: 0x1774, len: 0x17b0, bias: 0x1684 },
    ];
    // (after, before) for the rally and each toss: a row's cells 30/31 and 32/33 are its two tosses' counts (each
    // setup gets its own, so which toss is which doesn't matter here)
    type Counts = [([i32; 3], [i32; 3]); 3];
    let cell = |r: &str, i: usize| -> [i32; 3] {
        let v: Vec<i32> = r.split(',').nth(i).unwrap().split('/').map(|v| v.trim().parse().unwrap()).collect();
        [v[0], v[1], v[2]]
    };
    let mut cases: Vec<Counts> = rows
        .iter()
        .map(|r| {
            let s = ReachStats::from_tparam(r);
            [(s.after, s.before), (cell(r, 30), cell(r, 31)), (cell(r, 32), cell(r, 33))]
        })
        .collect();
    let mut seed = 0x0123_4567_89ab_cdefu64;
    for _ in 0..10_000 {
        let s = &mut seed;
        let mut three = || ([int(s, 0, 7), int(s, 0, 7), int(s, 0, 7)], [int(s, 0, 7), int(s, 0, 7), int(s, 0, 7)]);
        cases.push([three(), three(), three()]);
    }
    let mut known = known(&format!("timing_tables-{}", disc.name()));
    let mut borrowed = 0; // toss tables that took the rally table's first frames
    for case in &cases {
        let stroke = swing::timing(case[0].0, case[0].1);
        let (toss1, toss2) = (serve::timing(case[1].0, case[1].1, &stroke), serve::timing(case[2].0, case[2].1, &stroke));
        borrowed += (toss1 != swing::timing(case[1].0, case[1].1)) as usize + (toss2 != swing::timing(case[2].0, case[2].1)) as usize;
        let port = [stroke, toss1, toss2];
        let game = || {
            for o in (0..0x4c0).step_by(16) {
                ee.write(pl + 0x1300 + o, 16, 0);
            }
            for ((after, before), at) in case.iter().zip(counts) {
                for i in 0..3 {
                    ee.set_u32(pl + at + 4 * i as u32, after[i] as u32);
                    ee.set_u32(pl + at + 12 + 4 * i as u32, before[i] as u32);
                }
            }
            for f in setups {
                ee.call(f, &[pl as u64], &[], 200_000);
            }
            [tables[0].read(&ee, pl), tables[1].read(&ee, pl), tables[2].read(&ee, pl)]
        };
        known.check(port, game, || format!("{}: {case:?} (rally, toss 1, toss 2)", disc.name()));
    }
    eprintln!("{} cases: {borrowed} toss tables took the rally table's first frames", cases.len());
    known.finish();
    assert!(borrowed > 1000, "too few toss tables took the rally's frames ({borrowed})");
}
