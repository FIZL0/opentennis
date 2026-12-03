//! A pad bot's eyes: what it has seen of the ball, and where it thinks the ball will bounce.
//!
//! A person sees the ball late (the read delay), and judges a fast, curving ball worse than a slow, flat one, and
//! worse again while running flat out. The guess sharpens as the ball comes in. `Eyes` models that: each tick it takes
//! the `View` and gives back a `Sight`, the ball as it was `delay` ticks ago and a bounce estimate whose error grows
//! with the ball's speed, its curve (spin shows as curve) and the bot's own running speed, and shrinks as the bounce
//! nears.
//!
//! Deterministic: the error is drawn from the eyes' own generator, seeded per match by the caller. The sim's RNG is
//! never touched, so netplay stays in sync and stock matches stay exact.

use super::View;
use crate::ball::V3;
use std::collections::VecDeque;

/// The ball's radius: it bounces when its centre is this high (game y points down: heights are negative).
const RADIUS: f32 = 0.064;
/// What the eye expects gravity to do in one tick (m/tick², +y is down).
const GRAVITY: f32 = 0.002_450;
/// What the eye expects air drag to take off in one tick, times speed² (a flat ball slows this much).
const DRAG: f32 = 0.04;
/// A change of the ball's motion beyond this (m/tick) in one tick is a new flight: a hit or a bounce.
const KNOCK: f32 = 0.02;
/// Look-ahead limit: a bounce further off than this many ticks isn't guessed.
const HORIZON: u32 = 300;

/// The bot's eyes. One per bot per match.
#[derive(Clone, Debug)]
pub struct Eyes {
    /// Ticks between the ball being somewhere and the bot knowing it.
    pub delay: u32,
    /// The bounce error (metres) for a slow, flat ball the bot stands still for, `SHARP` ticks or more out.
    pub base_error: f32,
    seed: Seed,
    /// The ball as it was, newest last, `delay + 2` ticks at most.
    seen: VecDeque<(V3, V3)>,
    /// The bot's own position the tick before and its motion then (for how off-balance it is).
    last_me: Option<V3>,
    last_step: [f32; 2],
    /// The flight the bot is judging: its error direction (unit-ish, drawn once per flight) and its judged size.
    flight: Option<Flight>,
}

#[derive(Clone, Copy, Debug)]
struct Flight {
    dir: [f32; 2],
    size: f32,
}

/// What the bot knows of the ball this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    /// The ball and its per-tick motion, as they were `delay` ticks ago.
    pub ball: V3,
    pub ball_vel: V3,
    /// Where the bot thinks the ball will next bounce (x, z), and in how many ticks from now; `None` when it is
    /// rolling, on its way up from too low to tell, or too far off.
    pub bounce: Option<Bounce>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounce {
    pub at: [f32; 2],
    pub ticks: u32,
    /// How far off the guess is allowed to be this tick (metres): the drawn error times this is the miss.
    pub error: f32,
}

impl Eyes {
    /// Default skill (0 worst, 1 best).
    pub const SKILL: f32 = 0.5;
    /// The error is at its full size while the bounce is this many ticks or more away, and shrinks to nothing with it.
    pub const SHARP: f32 = 40.0;
    /// A ball this fast (m/tick, about 15 m/s) doubles the error; twice this fast triples it.
    pub const SPEED: f32 = 0.25;
    /// This much curve per tick (m/tick² beyond gravity) adds the base error once more.
    pub const CURVE: f32 = 0.002;
    /// Off-balance: running this fast (m/tick, about 6 m/s), or changing its run by `TURN` in a tick, adds the base
    /// error once more (both together at most once).
    pub const RUN: f32 = 0.1;
    pub const TURN: f32 = 0.02;

    /// Eyes at `skill`, their error seeded from `seed` (give each bot of each match its own).
    pub fn new(seed: u64, skill: f32) -> Eyes {
        let skill = skill.clamp(0.0, 1.0);
        Eyes {
            delay: (20.0 - 16.0 * skill).round() as u32,
            base_error: 0.2 + 1.2 * (1.0 - skill),
            seed: Seed(seed),
            seen: VecDeque::new(),
            last_me: None,
            last_step: [0.0; 2],
            flight: None,
        }
    }

    /// Takes this tick's view; returns what the bot knows, `None` until it has been watching `delay` ticks.
    pub fn look(&mut self, v: &View) -> Option<Sight> {
        let step = self.last_me.map_or([0.0; 2], |m| [v.me[0] - m[0], v.me[2] - m[2]]);
        let turn = len2([step[0] - self.last_step[0], step[1] - self.last_step[1]]);
        let off_balance = (len2(step) / Self::RUN + turn / Self::TURN).min(1.0);
        self.last_me = Some(v.me);
        self.last_step = step;
        self.seen.push_back((v.ball, v.ball_vel));
        while self.seen.len() > self.delay as usize + 2 {
            self.seen.pop_front();
        }
        let n = self.seen.len();
        if n <= self.delay as usize {
            return None;
        }
        let (ball, vel) = self.seen[n - 1 - self.delay as usize];
        let before = (n >= self.delay as usize + 2).then(|| self.seen[n - 2 - self.delay as usize].1);
        // the curve: how the motion changed beyond what gravity and drag do to a flat ball (spin shows as this)
        let accel = before.map(|b| [vel[0] - b[0], vel[1] - b[1], vel[2] - b[2]]);
        let speed = len3(vel);
        let flat = [-DRAG * speed * vel[0], GRAVITY - DRAG * speed * vel[1], -DRAG * speed * vel[2]];
        let curve_of = |a: V3| len3([a[0] - flat[0], a[1] - flat[1], a[2] - flat[2]]);
        let knocked = accel.is_none_or(|a| curve_of(a) > KNOCK);
        let accel = accel.filter(|_| !knocked).unwrap_or(flat);
        let curve = curve_of(accel);
        if knocked || self.flight.is_none() {
            // a new flight: the bot draws how it will misjudge it
            self.flight = Some(Flight { dir: self.seed.disc(), size: 0.0 });
        }
        let f = self.flight.as_mut().unwrap();
        f.size = self.base_error * (1.0 + speed / Self::SPEED + curve / Self::CURVE + off_balance);
        let flight = *f;
        let bounce = land(ball, vel, accel).map(|(at, behind)| {
            // the guess sharpens with how near the ball the bot sees is to its bounce; the bounce is that much less
            // the delay ticks from the bot's now
            let ticks = behind.saturating_sub(self.delay);
            let error = flight.size * (behind as f32 / Self::SHARP).min(1.0);
            Bounce { at: [at[0] + flight.dir[0] * error, at[1] + flight.dir[1] * error], ticks, error }
        });
        Some(Sight { ball, ball_vel: vel, bounce })
    }
}

/// Flies the seen ball on with constant `accel` until its centre is down to the ball's radius: (x, z) and ticks.
fn land(mut p: V3, mut v: V3, a: V3) -> Option<([f32; 2], u32)> {
    if p[1] >= -RADIUS {
        return None;
    }
    for t in 1..=HORIZON {
        v = [v[0] + a[0], v[1] + a[1], v[2] + a[2]];
        let q = [p[0] + v[0], p[1] + v[1], p[2] + v[2]];
        if q[1] >= -RADIUS {
            // the tick it crosses: place it where the path meets the ground
            let s = if q[1] == p[1] { 1.0 } else { (-RADIUS - p[1]) / (q[1] - p[1]) };
            return Some(([p[0] + (q[0] - p[0]) * s, p[2] + (q[2] - p[2]) * s], t));
        }
        p = q;
    }
    None
}

fn len2(v: [f32; 2]) -> f32 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

fn len3(v: V3) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// The eyes' own generator (splitmix64): never the sim's.
#[derive(Clone, Debug)]
pub(super) struct Seed(pub(super) u64);

impl Seed {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// −1..1.
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    }

    /// −1..1, more often near 0 (a triangle: the sum of two halves).
    pub(super) fn spread(&mut self) -> f32 {
        0.5 * (self.unit() + self.unit())
    }

    /// A point in the unit disc, more often near the middle (people are mostly close, sometimes way off).
    fn disc(&mut self) -> [f32; 2] {
        loop {
            let p = [self.unit(), self.unit()];
            let r = len2(p);
            if r <= 1.0 {
                return [p[0] * r, p[1] * r];
            }
        }
    }
}
