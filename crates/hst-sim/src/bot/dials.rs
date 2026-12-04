//! A human-like computer player's skill: a few dials, and the named levels that set them. `HumanBot` puts the
//! eyes, head, hands and memory together at a level, the bot the character select seats when a computer player is
//! made human-like.
//!
//! The dials are the things that make a person play better or worse, never knowledge a person couldn't have:
//! - read delay: how late it sees the ball (ticks);
//! - read noise: how far off its bounce read is for an easy ball (metres; fast, curving balls and running
//!   flat out make it worse, see `eyes`);
//! - timing jitter: how many ticks either side of its intended press a press lands, and how far its stick wobbles;
//! - tactics depth: this ball only, or this one and the next (`head::TacticsDepth`);
//! - memory: whether it learns the opponent's habits during the match (`memory`).
//!
//! Every random draw comes from the bot's own generators, seeded per match by the caller. The sim's RNG is never
//! touched, so netplay stays in sync and a match without the bot plays exactly as before.

use super::eyes::{Eyes, Sight};
use super::hands::{Hands, Plan, Spot};
use super::head::{Head, Situation, TacticsDepth};
use super::memory::Memory;
use super::{Around, Bot, Moment, View, VirtualPad, pad};
use crate::lines::{BASELINE, SERVICE_LINE, SINGLES_SIDELINE};

/// The skill dials.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dials {
    /// Ticks between the ball being somewhere and the bot knowing it.
    pub read_delay: u32,
    /// The bounce read's error (m) for a slow, flat ball while standing.
    pub read_noise: f32,
    /// Press timing spread (ticks).
    pub timing_jitter: f32,
    /// Stick angle spread (degrees).
    pub stick_jitter: f32,
    pub depth: TacticsDepth,
    /// Learns the opponent's habits during the match.
    pub memory: bool,
}

/// The named levels a player picks from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Level {
    /// A decent club player: sees the ball late, misjudges fast balls, plays the open court, learns nothing.
    #[default]
    Club,
    /// A strong player, about the stock computer player's match: early, steady read, tidy timing, thinks a ball
    /// ahead and learns the opponent's habits.
    Pro,
    /// The sharpest: sees the ball almost at once and reads it nearly true, presses on the frame; beats the stock
    /// computer player without knowing anything a person couldn't.
    Ace,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Club, Level::Pro, Level::Ace];

    /// Its name on screen.
    pub fn name(self) -> &'static str {
        match self {
            Level::Club => "Club",
            Level::Pro => "Pro",
            Level::Ace => "Ace",
        }
    }

    /// Its short word for a flag or setting (`from_word` reads it back).
    pub fn word(self) -> &'static str {
        match self {
            Level::Club => "club",
            Level::Pro => "pro",
            Level::Ace => "ace",
        }
    }

    pub fn from_word(w: &str) -> Option<Level> {
        Level::ALL.into_iter().find(|l| l.word().eq_ignore_ascii_case(w.trim()))
    }

    /// The next level, round the list (the select's left/right).
    pub fn next(self, step: i32) -> Level {
        let n = Level::ALL.len() as i32;
        let i = Level::ALL.iter().position(|&l| l == self).unwrap() as i32;
        Level::ALL[(i + step).rem_euclid(n) as usize]
    }

    pub fn dials(self) -> Dials {
        match self {
            Level::Club => Dials {
                read_delay: 14,
                read_noise: 0.8,
                timing_jitter: 2.0,
                stick_jitter: 9.0,
                depth: TacticsDepth::OpenCourt,
                memory: false,
            },
            Level::Pro => Dials {
                read_delay: 4,
                read_noise: 0.15,
                timing_jitter: 0.3,
                stick_jitter: 2.0,
                depth: TacticsDepth::NextBall,
                memory: true,
            },
            Level::Ace => Dials {
                read_delay: 2,
                read_noise: 0.05,
                timing_jitter: 0.0,
                stick_jitter: 0.0,
                depth: TacticsDepth::NextBall,
                memory: true,
            },
        }
    }
}

/// The human-like computer player: eyes, head, hands and (on a level that has it) memory, set by `Dials`.
#[derive(Clone, Debug)]
pub struct HumanBot {
    pub dials: Dials,
    eyes: Eyes,
    hands: Hands,
    head: Head,
    memory: Option<Memory>,
    serve: Serve,
    /// The seen ball has bounced on the bot's half this flight, and its height motion the tick before (to see it).
    bounced: bool,
    fall: f32,
    seed: u64,
}

/// The bot's own serve: toss, then the hit press, aimed at a box corner.
#[derive(Clone, Copy, Debug, Default)]
struct Serve {
    /// The tick of the toss press, and the ticks after it the hit press goes (jittered per serve).
    tossed: Option<(u32, u32)>,
    /// Where in the far service box it aims (x as a share of the sideline: wide or down the middle).
    wide: bool,
}

impl HumanBot {
    /// Ticks from the toss press to the hit press, before jitter.
    pub const SERVE_HIT: u32 = 30;
    /// How the bot expects a ball to bounce: the share of its fall speed it comes up with, and of its pace along
    /// the court it keeps (a slice keeps less: the bot can't see spin until it bounces, so it misjudges those).
    pub const BOUNCE_UP: f32 = 0.7;
    pub const BOUNCE_KEEP: f32 = 0.83;
    /// It meets a bounced ball no higher than this (m).
    pub const REACH_HEIGHT: f32 = 1.4;
    /// How fast it expects to run (m/tick).
    pub const RUN: f32 = 0.07;
    /// A ball it reads it would meet this much (m) in front of its contact line is short: it runs in to it.
    pub const SHORT: f32 = 0.3;
    /// With no ball coming it goes back to this far (m) behind its baseline.
    pub const HOME: f32 = 0.4;

    /// The bot at `dials`; `seed` seeds its eyes, hands and serve (give each bot of each match its own).
    pub fn new(dials: Dials, seed: u64) -> HumanBot {
        let mut eyes = Eyes::new(seed ^ 0x6579_6573, Eyes::SKILL);
        eyes.delay = dials.read_delay;
        eyes.base_error = dials.read_noise;
        let hands = Hands::exact(seed ^ 0x6861_6e64).with_jitter(dials.timing_jitter, dials.stick_jitter.to_radians());
        HumanBot {
            dials,
            eyes,
            hands,
            head: Head::new(dials.depth),
            memory: dials.memory.then(Memory::new),
            serve: Serve::default(),
            bounced: false,
            fall: 0.0,
            seed: seed ^ 0x7365_7276,
        }
    }

    pub fn at(level: Level, seed: u64) -> HumanBot {
        HumanBot::new(level.dials(), seed)
    }

    /// Whether it learns habits (memory on).
    pub fn remembers(&self) -> bool {
        self.memory.is_some()
    }

    /// The bot's own draw (splitmix64), uniform in -1..1.
    fn spread(&mut self) -> f32 {
        self.seed = self.seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    }

    fn serve(&mut self, v: &View, pad: &mut VirtualPad) {
        let Some((at, after)) = self.serve.tossed else {
            // stands still, then tosses (a strong toss)
            pad.centre();
            if pad.press(pad::CROSS) {
                let after = (Self::SERVE_HIT as f32 + self.spread() * self.dials.timing_jitter).round().max(1.0) as u32;
                self.serve = Serve { tossed: Some((v.tick, after)), wide: self.spread() > 0.0 };
            }
            return;
        };
        // the aim: the far service box, cross-court from where it stands, wide or down the middle
        let f = if v.me[2] > 0.0 { -1.0 } else { 1.0 };
        let side = if v.me[0] * f > 0.0 { -1.0 } else { 1.0 };
        let x = side * f * if self.serve.wide { SINGLES_SIDELINE - 0.6 } else { 0.6 };
        let target = [x, f * (SERVICE_LINE - 0.8)];
        let d = [target[0] - v.me[0], target[1] - v.me[2]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        pad.run([d[0] / len, d[1] / len], v.flipped);
        if v.tick.wrapping_sub(at) >= after && pad.press(pad::CROSS) {
            // pressed again on a late toss (a toss that lands is tossed again): the next press is a new toss
            self.serve.tossed = Some((v.tick, Self::SERVE_HIT * 2));
        }
    }
}

/// Where (game x, z) and in how many ticks the bot reads it can best meet a ball it reads bouncing on its half
/// first. It flies what it sees on with gravity, bounced as it expects (`HumanBot::BOUNCE_UP`, `BOUNCE_KEEP`) unless
/// it saw the bounce already (`bounced`). Then it takes the first point after the bounce, below `REACH_HEIGHT`, that
/// it can run to in time at `RUN` (standing `Hands::AHEAD` behind it); if there is none, the last point before the
/// second bounce. `None` when the ball isn't coming its way or flies past it in the air.
pub fn best_meet(me: [f32; 3], s: &Sight, bounced: bool) -> Option<([f32; 2], u32)> {
    const GRAVITY: f32 = 0.002_450;
    const RADIUS: f32 = 0.064;
    let (mut p, mut v) = (s.ball, s.ball_vel);
    if v[2] * me[2] <= 0.0 {
        return None;
    }
    let back = me[2].signum();
    let mut up = bounced;
    let mut last = None;
    for t in 1..240u32 {
        v[1] += GRAVITY;
        p = [p[0] + v[0], p[1] + v[1], p[2] + v[2]];
        // past the bot's end before a bounce on its half: a volley or a ball it lets go
        if !up && (p[2] - me[2]) * me[2] > 0.0 {
            return None;
        }
        if p[1] >= -RADIUS && v[1] > 0.0 {
            if up || p[2] * me[2] <= 0.0 {
                // the second bounce (or one on the other half): the last chance was the tick before
                return if p[2] * me[2] > 0.0 { last } else { None };
            }
            up = true;
            v = [v[0] * HumanBot::BOUNCE_KEEP, -v[1] * HumanBot::BOUNCE_UP, v[2] * HumanBot::BOUNCE_KEEP];
            continue;
        }
        if up && p[2] * me[2] > 0.0 && -p[1] <= HumanBot::REACH_HEIGHT {
            let stand = [p[0], p[2] + back * Hands::AHEAD];
            let far = ((stand[0] - me[0]).powi(2) + (stand[1] - me[2]).powi(2)).sqrt();
            last = Some(([p[0], p[2]], t));
            if far <= HumanBot::RUN * t as f32 {
                return last;
            }
        }
    }
    last
}

impl Bot for HumanBot {
    fn tick(&mut self, v: &View, pad: &mut VirtualPad) {
        // with no opponent in sight: one mirrored across the net, love-all
        let them = [-v.me[0], v.me[1], -v.me[2]];
        self.tick_around(v, &Around { them, score: Default::default() }, pad);
    }

    fn tick_around(&mut self, v: &View, around: &Around, pad: &mut VirtualPad) {
        // the eyes and the memory watch every tick, so they have the ball's history when it matters
        let sight = self.eyes.look(v);
        if let Some(m) = self.memory.as_mut() {
            m.watch(v, around.them);
        }
        let lean = self.memory.as_ref().and_then(|m| m.lean(v, around.them, sight.as_ref())).map(|l| l.at);
        match v.moment {
            Moment::Serve if v.serving => return self.serve(v, pad),
            Moment::Between => {
                self.serve.tossed = None;
                pad.centre();
                return;
            }
            _ => self.serve.tossed = None,
        }
        let habits = Default::default();
        let situation = sight.as_ref().map(|s| Situation {
            me: v.me,
            them: around.them,
            sight: s,
            delay: self.eyes.delay,
            score: around.score,
            habits: self.memory.as_ref().map_or(&habits, |m| m.habits()),
        });
        // the bounce on its half, as it sees it: falling one tick (+y is down), rising the next
        if let Some(s) = sight.as_ref() {
            if s.ball_vel[2] * v.me[2] <= 0.0 {
                self.bounced = false;
            } else {
                self.bounced |= s.ball[2] * v.me[2] > 0.0 && self.fall > 0.0 && s.ball_vel[1] < 0.0;
            }
            self.fall = s.ball_vel[1];
        }
        let plan = match situation.as_ref().and_then(|s| self.head.choose(s)) {
            Some(choice) => {
                if let Some(m) = self.memory.as_mut() {
                    m.played(choice.shot);
                }
                let mut plan = choice.plan();
                // a short ball: it runs in to meet it on the way down, rather than wait where it stands
                let back = v.me[2].signum();
                let short = sight.as_ref().and_then(|s| best_meet(v.me, s, self.bounced)).filter(|(at, _)| (v.me[2] - at[1]) * back > Hands::AHEAD + Self::SHORT);
                if let Some((at, _)) = short {
                    plan.to = Spot::At([at[0], at[1] + back * Hands::AHEAD]);
                }
                plan
            }
            // no ball coming: back to the middle of its baseline (or where it expects the next ball)
            None if v.moment == Moment::Rally => {
                let home = v.me[2].signum() * (BASELINE + Self::HOME);
                Plan { to: Spot::At(lean.map_or([0.0, home], |l| [l[0], home])), ..Plan::default() }
            }
            // waiting on the opponent's serve: where the memory says, else where it stands
            None => Plan { to: lean.map_or(Spot::Still, Spot::At), ..Plan::default() },
        };
        self.hands.tick(v, sight.as_ref(), self.eyes.delay, &plan, pad);
    }
}
