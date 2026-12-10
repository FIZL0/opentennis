//! The timing tables' setup (`hst_sim::swing::timing`, `hst_sim::serve::timing`) against the program's own routine,
//! through the oracle, on every disc whose program has it named (`research/oracle.txt`): the Japanese one (task
//! M163a1a1), from a RAM image of a bot match on that disc (`common::match_ram`).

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
/// (`swing::timing`): grades, length and depth bias, for the disc's 14 characters and 10k random counts. The US and
/// European setups have no routine in the oracle (the US tables are proven against recordings: hst-sim's
/// tests/timing.rs and tests/serve.rs).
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
