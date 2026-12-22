//! A pad bot's eyes (`hst_sim::bot::eyes`): late sight, a bounce guess that sharpens as the ball comes in and
//! misses more on fast balls.

use hst_sim::ball::{Ball, Params};
use hst_sim::bot::eyes::{Eyes, Sight};
use hst_sim::bot::{Moment, View};

const RADIUS: f32 = 0.064;

/// A ball struck from the far baseline (z = +11, 1 m up; game y points down) at `speed` m/tick toward the bot,
/// lofted to come down (drag aside) about 17 m on, deep in the bot's half.
fn shot(speed: f32, spin: f32) -> Ball {
    let t = 17.0 / speed;
    let vy = (1.0 - RADIUS - 0.5 * 0.00245 * t * t) / t;
    Ball { pos: [1.0, -1.0, 11.0], vel: [-0.1 * speed, vy, -speed], spin }
}

/// The ball's flight to its bounce, tick by tick, then on through the ground long enough for the bot's late sight to
/// reach the bounce (the eyes give no guess for a ball below it); and the true bounce point (x, z).
fn flight(b: Ball) -> (Vec<Ball>, [f32; 2]) {
    let p = Params::default();
    let mut b = b;
    let mut path = vec![b];
    loop {
        let was = b.pos;
        b.fly(&p);
        if b.pos[1] >= -RADIUS {
            let s = (-RADIUS - was[1]) / (b.pos[1] - was[1]);
            let truth = [was[0] + (b.pos[0] - was[0]) * s, was[2] + (b.pos[2] - was[2]) * s];
            for _ in 0..24 {
                path.push(b);
                b.fly(&p);
            }
            return (path, truth);
        }
        path.push(b);
    }
}

/// The bot watches the flight, standing (or running at `run` m/tick along x) at the near baseline.
fn watch(eyes: &mut Eyes, path: &[Ball], run: f32) -> Vec<Option<Sight>> {
    watch_from(eyes, path, |t| run * t as f32)
}

/// The bot watches the flight from x = `at(tick)` on the near baseline.
fn watch_from(eyes: &mut Eyes, path: &[Ball], at: impl Fn(u32) -> f32) -> Vec<Option<Sight>> {
    path.iter()
        .enumerate()
        .map(|(t, b)| {
            let me = [at(t as u32), 0.0, -11.0];
            let v = View { tick: t as u32, moment: Moment::Rally, serving: false, me, ball: b.pos, ball_vel: b.vel, flipped: false };
            eyes.look(&v)
        })
        .collect()
}

fn miss(s: &Sight, truth: [f32; 2]) -> f32 {
    let b = s.bounce.expect("a bounce guess");
    ((b.at[0] - truth[0]).powi(2) + (b.at[1] - truth[1]).powi(2)).sqrt()
}

/// The sights with a bounce guess: the ones of the flight before its bounce.
fn guesses(s: Vec<Option<Sight>>) -> Vec<Sight> {
    s.into_iter().flatten().filter(|s| s.bounce.is_some()).collect()
}

/// Mean miss over 64 seeds, `ticks_out` ticks before the bot's last sight of the ball in the air.
fn mean_miss(speed: f32, spin: f32, run: f32, ticks_out: usize) -> f32 {
    let (path, truth) = flight(shot(speed, spin));
    let total: f32 = (0..64)
        .map(|seed| {
            let s = guesses(watch(&mut Eyes::new(seed, Eyes::SKILL), &path, run));
            miss(&s[s.len() - 1 - ticks_out], truth)
        })
        .sum();
    total / 64.0
}

#[test]
fn the_ball_is_seen_after_the_read_delay() {
    let mut eyes = Eyes::new(1, Eyes::SKILL);
    assert_eq!(eyes.delay, 12);
    let (path, _) = flight(shot(0.3, 0.0));
    let s = watch(&mut eyes, &path, 0.0);
    assert!(s[..12].iter().all(Option::is_none));
    for t in 12..s.len() {
        assert_eq!(s[t].unwrap().ball, path[t - 12].pos, "tick {t}");
    }
    // better eyes read sooner
    assert!(Eyes::new(1, 1.0).delay < 12 && Eyes::new(1, 0.0).delay > 12);
}

#[test]
fn the_guess_converges_on_the_true_bounce() {
    for seed in 0..32 {
        let (path, truth) = flight(shot(0.35, 0.0));
        let s = watch(&mut Eyes::new(seed, Eyes::SKILL), &path, 0.0);
        let s = guesses(s);
        let misses: Vec<f32> = s.iter().map(|s| miss(s, truth)).collect();
        let last = *misses.last().unwrap();
        assert!(last < 0.1, "seed {seed}: last guess {last} m off");
        // the allowed error shrinks every tick once the bounce is close
        let errs: Vec<f32> = s.iter().map(|s| s.bounce.unwrap().error).collect();
        assert!(errs.windows(2).rev().take(20).all(|w| w[1] <= w[0]), "seed {seed}: {errs:?}");
    }
    assert!(mean_miss(0.35, 0.0, 0.0, 30) > 4.0 * mean_miss(0.35, 0.0, 0.0, 0));
}

#[test]
fn the_error_widens_with_speed_spin_and_running() {
    let slow = mean_miss(0.2, 0.0, 0.0, 20);
    let fast = mean_miss(0.45, 0.0, 0.0, 20);
    assert!(fast > slow * 1.3, "slow {slow} fast {fast}");
    let spun = mean_miss(0.2, 6.0, 0.0, 20);
    assert!(spun > slow * 1.1, "flat {slow} spun {spun}");
    let running = mean_miss(0.2, 0.0, 0.1, 20);
    assert!(running > slow * 1.2, "standing {slow} running {running}");
}

#[test]
fn same_seed_same_eyes() {
    let (path, _) = flight(shot(0.3, 2.0));
    let a = watch(&mut Eyes::new(7, Eyes::SKILL), &path, 0.05);
    let b = watch(&mut Eyes::new(7, Eyes::SKILL), &path, 0.05);
    let c = watch(&mut Eyes::new(8, Eyes::SKILL), &path, 0.05);
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn a_bot_changing_direction_misjudges_more() {
    let (path, truth) = flight(shot(0.2, 0.0));
    let mean = |at: &dyn Fn(u32) -> f32| {
        (0..64)
            .map(|seed| {
                let s = guesses(watch_from(&mut Eyes::new(seed, Eyes::SKILL), &path, at));
                miss(&s[s.len() - 21], truth)
            })
            .sum::<f32>()
            / 64.0
    };
    let still = mean(&|_| 0.0);
    // shuffling side to side: slow, but turning every tick
    let shuffle = mean(&|t| if t % 2 == 0 { 0.0 } else { 0.03 });
    assert!(shuffle > still * 1.2, "still {still} shuffling {shuffle}");
}
