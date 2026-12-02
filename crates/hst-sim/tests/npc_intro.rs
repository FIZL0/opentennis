//! The walking spectators through the court intro against the real game (`fixtures/b853/intro_c4.bin`, court 4,
//! doubles, recorded every frame from the intro's third tick by `tools/record_npc.py` with `HST_GM=1`; not in git,
//! skipped when absent). The original runs the walkers' ordinary tick on every intro tick: from the first
//! sample, each walker stepped once per sample must match the game's animation, frames, speed, mode and stagger
//! counter bit for bit while the match is still in the intro's phase.

use hst_data::fixture;
use hst_sim::npc;

#[test]
fn walkers_cheer_through_the_intro() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let Ok(d) = fixture::read(format!("{root}/fixtures/b853/intro_c4.bin")) else {
        fixture::skip("b853/intro_c4.bin missing, skipped");
        return;
    };
    let u = |b: &[u8], o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
    let f = |b: &[u8], o: usize| f32::from_bits(u(b, o));
    let n = u(&d, 0) as usize;
    // the sample: vsync, the match's globals, the court generator, the gallery manager's two parts, the judge, each
    // walker (object, animation controller, animation header), then the match object
    let (g, mgr2) = (4, 4 + 0x180 + 0x9d0 + 0x280);
    let wo = |k: usize| mgr2 + 0x20 + 8 + k * 0x380;
    let gm = wo(n);
    let samples: Vec<&[u8]> = d[4 + 4 * n..].chunks_exact(gm + 0x360).collect();
    let (court, players) = (u(samples[0], g + 0x10), u(samples[0], g + 0x24));
    assert_eq!((court, players, n), (4, 4, 4), "recorded on court 4, doubles, 4 walkers");
    let state = |s: &[u8], k: usize| {
        let (o, c) = (wo(k), wo(k) + 0x310);
        let anim = u(s, o + 200);
        let mut lens = [0f32; 7];
        lens[anim as usize] = f(s, wo(k) + 0x350 + 0x2c);
        npc::Walker {
            slot: u(s, o + 0xbc),
            mode: u(s, o + 0x210) as u8,
            counter: u(s, o + 0xd0) as i32,
            anim,
            looping: matches!(anim, 3 | 5),
            frame: f(s, c + 0x38),
            next: f(s, c + 0x3c),
            speed: f(s, c + 0x34),
            advancing: s[o + 0xcc] != 0,
            lens,
            ..Default::default()
        }
    };
    let phase = |s: &[u8]| u(s, gm + 0x54);
    let intro = samples.iter().take_while(|s| phase(s) == phase(samples[0])).count();
    let mut walkers: Vec<npc::Walker> = (0..n).map(|k| state(samples[0], k)).collect();
    assert!(walkers.iter().all(|w| w.anim == npc::anim::CHEER && w.counter == -1), "the match-start cheer: {walkers:?}");
    // a long frame (the game stood still a few vsyncs) is caught up after it, and a sample there can be read mid-frame
    // (the walkers ticked, the manager's counter not yet): next to a sample where the manager's counter didn't go up
    // by one, a sample may be 0 to 2 ticks on (the same for every walker); every other sample exactly one. The
    // walkers carry their own stepped state through, and their ticks add up to the manager's.
    let counter = |i: usize| u(samples[i], mgr2 + 0x14);
    let steady = |i: usize| i == 0 || counter(i) == counter(i - 1) + 1;
    let (mut ticks, mut leeway) = (0, 0);
    for (i, s) in samples.iter().enumerate().take(intro).skip(1) {
        assert_eq!(u(s, 0), u(samples[i - 1], 0) + 1, "a frame missed before sample {i}");
        let want: Vec<npc::Walker> = (0..n).map(|k| state(s, k)).collect();
        let long = !(i.saturating_sub(1)..(i + 2).min(intro)).all(steady);
        let after = |m: usize| -> Vec<npc::Walker> {
            let mut ws = walkers.clone();
            for (k, w) in ws.iter_mut().enumerate() {
                for _ in 0..m {
                    // the manager's tick only paces the idle loops; the cheer advances every tick
                    w.step(players, false, 0, &mut || panic!("walker {k} drew at sample {i}"));
                }
            }
            ws
        };
        let steps = if long { (0..=2).find(|&m| after(m) == want) } else { Some(1).filter(|&m| after(m) == want) };
        let Some(steps) = steps else {
            panic!("sample {i} (vsync {}): from {walkers:?}\n want {want:?}", u(s, 0));
        };
        walkers = after(steps);
        ticks += steps;
        leeway += long as usize;
    }
    let (first, last) = (u(samples[0], mgr2 + 0x14), u(samples[intro - 1], mgr2 + 0x14));
    assert_eq!(ticks as u32, last - first, "walker ticks against the manager's");
    eprintln!("court {court}: {intro} intro samples, {ticks} ticks of {n} walkers, {leeway} samples by a long frame");
    assert!(intro >= 390, "only {intro} samples in the intro");
}
