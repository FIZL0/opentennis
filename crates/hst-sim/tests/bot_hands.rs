//! A pad bot's hands (`hst_sim::bot::hands`): presses timed off the bot's own read of the ball, jitter on the
//! press and the stick, and late or wrong reads making late or wrong swings.

use hst_sim::ball::{Ball, COURTS, Flight, Shot, rows4};
use hst_sim::bot::eyes::Eyes;
use hst_sim::bot::hands::{Hands, Plan};
use hst_sim::bot::pad::{self, VirtualPad};
use hst_sim::bot::{Moment, View};
use hst_sim::shot::kind;
use hst_sim::swing::{self, PathPoint, Reach, grade};

const ID: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// A ball struck from (x 1, 1 m up, `from` z) at `speed` m/tick toward −z, its loft found so its first bounce is
/// `land` m on (drag and all).
fn shot(from: f32, speed: f32, land: f32, spin: f32) -> Ball {
    let ball = |vy: f32| Ball {
        pos: [1.0, -1.0, from],
        vel: [-0.05 * speed, vy, -speed],
        spin,
    };
    let first_bounce = |vy: f32| {
        let p = flight(ball(vy), 400);
        // the bounce: falling (+y is down) one tick, rising the next
        (2..p.len())
            .find(|&k| p[k - 1][1] > p[k - 2][1] && p[k][1] < p[k - 1][1])
            .map_or(f32::MAX, |k| from - p[k][2])
    };
    // more loft (vy more negative: up) carries further
    let (mut lo, mut hi) = (-0.3f32, 0.1f32);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if first_bounce(mid) > land {
            lo = mid
        } else {
            hi = mid
        }
    }
    ball(0.5 * (lo + hi))
}

/// The ball's positions tick by tick, bouncing on court 0, for `ticks` ticks.
fn flight(b: Ball, ticks: usize) -> Vec<[f32; 3]> {
    let (shot, court) = (Shot::default(), COURTS[0]);
    let mut f = Flight::new(b, rows4(ID), rows4(ID));
    f.net = false;
    (0..ticks)
        .map(|_| {
            let p = f.ball.pos;
            f.step(&shot, &court);
            p
        })
        .collect()
}

/// The bounces each tick of the same flight as `flight`.
fn bounces(b: Ball, ticks: usize) -> Vec<i32> {
    let (shot, court) = (Shot::default(), COURTS[0]);
    let mut f = Flight::new(b, rows4(ID), rows4(ID));
    f.net = false;
    (0..ticks)
        .map(|_| {
            let n = f.bounces;
            f.step(&shot, &court);
            n
        })
        .collect()
}

/// A player's reach for the sim's contact search: a made-up character (the real ones come from the disc) whose
/// stroke contact point is `Hands::AHEAD` in front of it, with the timing tables of `timing([2, 2, 4], [2, 2, 4])`.
fn reach() -> Reach {
    Reach {
        base: 1.0,
        reach: 1.5,
        stroke_height: 0.8,
        volley_height: 1.6,
        smash_top: 3.2,
        smash_bottom: 2.5,
        smash_middle: 2.85,
        ahead: Hands::AHEAD,
        smash_ahead: 0.3,
        body_low: 0.2,
        body_high: 0.2,
        grades: swing::timing([2, 2, 4], [2, 2, 4]).0,
        hand: 1.0,
        dive_arm: [[[0.0; 4]; 4]; 2],
    }
}

/// The sim's own grading of a press on tick `press` by a player at `me` facing +z: the contact search over the
/// true ball's path from then, and the frame it locks onto (frames from the press) with its timing grade; `None`: the
/// press finds nothing to hit (a whiff).
fn graded(b: Ball, path: &[[f32; 3]], me: [f32; 2], press: usize) -> Option<(usize, u8)> {
    let n = bounces(b, path.len());
    let ahead: Vec<PathPoint> = (press..path.len())
        .map(|k| PathPoint {
            pos: path[k],
            bounces: n[k],
        })
        .collect();
    let r = reach();
    let s = swing::search(&r, &ahead, [me[0], 0.0, me[1]], 1.0, kind::TOPSPIN)?;
    Some((s.frame, r.grades[s.frame]))
}

/// The bot stands at (`me_x`, `me_z`) and watches the flight with `eyes`, working its pad with `hands`: the ticks it
/// pressed the shot button, and its stick each tick.
fn play(
    eyes: &mut Eyes,
    hands: &mut Hands,
    path: &[[f32; 3]],
    me: [f32; 2],
) -> (Vec<usize>, Vec<(u8, u8)>) {
    let mut pad = VirtualPad::default();
    let (mut presses, mut sticks) = (vec![], vec![]);
    for (t, &ball) in path.iter().enumerate() {
        let before = if t == 0 { ball } else { path[t - 1] };
        let me3 = [me[0], 0.0, me[1]];
        let v = View {
            tick: t as u32,
            moment: Moment::Rally,
            serving: false,
            me: me3,
            ball,
            ball_vel: [
                ball[0] - before[0],
                ball[1] - before[1],
                ball[2] - before[2],
            ],
            flipped: false,
        };
        let sight = eyes.look(&v);
        hands.tick(&v, sight.as_ref(), eyes.delay, &Plan::default(), &mut pad);
        let p = pad.send();
        if p.buttons & pad::CROSS != 0 {
            presses.push(t);
        }
        sticks.push((p.lx, p.ly));
    }
    (presses, sticks)
}

/// Eyes that see the ball at once and judge it exactly.
fn perfect_eyes() -> Eyes {
    let mut e = Eyes::new(0, 1.0);
    (e.delay, e.base_error) = (0, 0.0);
    e
}

/// The press graded by the sim (`graded`): its contact frame minus the sweet frame (0 the sweet frame, negative a
/// late press), and the grade; a whiff counts as later than any hit.
fn press(eyes: &mut Eyes, hands: &mut Hands, b: Ball, me: [f32; 2]) -> (i32, u8) {
    let path = flight(b, 160);
    let (presses, _) = play(eyes, hands, &path, me);
    assert_eq!(presses.len(), 1, "one press per coming ball: {presses:?}");
    graded(b, &path, me, presses[0])
        .map_or((-(Hands::SWEET as i32) - 1, grade::NONE), |(frame, g)| {
            (frame as i32 - Hands::SWEET as i32, g)
        })
}

fn timing(eyes: &mut Eyes, hands: &mut Hands, b: Ball, me: [f32; 2]) -> i32 {
    press(eyes, hands, b, me).0
}

/// Ground strokes from the baseline at three paces and with spin, and a volley at the net.
fn cases() -> Vec<(Ball, [f32; 2])> {
    let mut out: Vec<_> = [
        (0.4, 0.0),
        (0.55, 0.0),
        (0.7, 0.0),
        (0.55, 6.0),
        (0.55, -6.0),
    ]
    .into_iter()
    .map(|(speed, spin)| (shot(11.0, speed, 16.0, spin), [0.5, -11.0]))
    .collect();
    out.push((shot(11.0, 0.55, 16.0, 0.0), [0.5, -3.0]));
    out
}

#[test]
fn with_no_jitter_and_no_delay_it_presses_on_the_sweet_frame() {
    for (i, (b, me)) in cases().into_iter().enumerate() {
        // the sim's contact search grades the press: sweet, or a clean frame beside it
        let (off, g) = press(&mut perfect_eyes(), &mut Hands::exact(1), b, me);
        assert!(
            grade::clean(g),
            "case {i}: {off} frames off the sweet frame, grade {g}"
        );
    }
}

#[test]
fn with_jitter_its_presses_spread_around_the_sweet_frame() {
    let (b, me) = (shot(11.0, 0.5, 16.0, 0.0), [0.5, -11.0]);
    let exact = timing(&mut perfect_eyes(), &mut Hands::exact(1), b, me);
    let offs: Vec<i32> = (0..128)
        .map(|seed| {
            timing(
                &mut perfect_eyes(),
                &mut Hands::new(seed, Eyes::SKILL),
                b,
                me,
            ) - exact
        })
        .collect();
    let jitter = Hands::new(0, Eyes::SKILL).timing_jitter;
    let mean = offs.iter().sum::<i32>() as f32 / offs.len() as f32;
    assert!(
        offs.iter().any(|&o| o < 0) && offs.iter().any(|&o| o > 0),
        "{offs:?}"
    );
    assert!(mean.abs() < 0.4, "mean {mean}");
    assert!(
        offs.iter().all(|&o| o.abs() as f32 <= jitter + 0.5),
        "{offs:?}"
    );
    // most presses near the bot's aim, a few out at the edge
    let near = offs.iter().filter(|&&o| o.abs() <= 1).count();
    assert!(
        near > offs.len() / 2,
        "{near} of {} within a tick",
        offs.len()
    );
    // the same seed jitters the same way
    let again: Vec<i32> = (0..128)
        .map(|seed| {
            timing(
                &mut perfect_eyes(),
                &mut Hands::new(seed, Eyes::SKILL),
                b,
                me,
            ) - exact
        })
        .collect();
    assert_eq!(offs, again);
}

#[test]
fn a_late_read_swings_late() {
    // a fast ball at a bot at the net that sees it 12 ticks late: it reaches the racket before the bot could time it
    let mut eyes = Eyes::new(0, Eyes::SKILL);
    eyes.base_error = 0.0;
    assert_eq!(eyes.delay, 12);
    let off = timing(
        &mut eyes,
        &mut Hands::exact(1),
        shot(2.0, 0.7, 12.0, 0.0),
        [0.5, -3.0],
    );
    assert!(off < -1, "{off}");
    // the same ball from the far baseline gives it time: on the sweet frame again
    let off = timing(
        &mut eyes.clone(),
        &mut Hands::exact(1),
        shot(11.0, 0.7, 16.0, 0.0),
        [0.5, -11.0],
    );
    assert!(off.abs() <= 1, "{off}");
}

#[test]
fn misreads_mistime_the_swing() {
    // jitter-free hands behind eyes that misjudge: the presses spread from the misreads alone
    // a deep ball, met soon after its bounce: the bot decides while the ball is still well short of it
    let (b, me) = (shot(11.0, 0.7, 20.0, 6.0), [0.5, -11.0]);
    let offs: Vec<i32> = (0..64)
        .map(|seed| {
            let mut eyes = Eyes::new(seed, 0.0);
            timing(&mut eyes, &mut Hands::exact(1), b, me)
        })
        .collect();
    assert!(offs.iter().any(|&o| o != offs[0]), "{offs:?}");
    assert!(offs.iter().any(|&o| o.abs() > 1), "{offs:?}");
}

#[test]
fn the_stick_runs_toward_the_read_and_wobbles_with_jitter() {
    let path = flight(shot(11.0, 0.5, 16.0, 0.0), 40);
    let me = [3.0, -11.0];
    // the ball comes in near x = 0..1: the stick pushes left (low lx), not up or down much
    let (_, sticks) = play(&mut perfect_eyes(), &mut Hands::exact(1), &path, me);
    let (lx, ly) = sticks[30];
    assert!(lx < 0x10 && (ly as i32 - 0x80).abs() < 8, "{lx:#x} {ly:#x}");
    // jittered: the push leans off that line, differently from hold to hold
    let (_, wobbly) = play(&mut perfect_eyes(), &mut Hands::new(3, 0.0), &path, me);
    let lys: Vec<u8> = wobbly[8..40].iter().map(|s| s.1).collect();
    assert!(lys.iter().any(|&y| (y as i32 - 0x80).abs() > 8), "{lys:?}");
    assert!(lys.iter().any(|&y| y != lys[0]), "{lys:?}");
}
