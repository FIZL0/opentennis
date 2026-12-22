//! A pad bot's hands: the stick and the shot button, worked from what its eyes read (`eyes::Sight`), never from the
//! true ball.
//!
//! A person runs toward where they think the ball will be met and presses the shot button when they think it is
//! the sweet frame away (`SWEET` ticks before the ball reaches the racket). `Hands` does that from the bot's own read:
//! a misjudged bounce puts the bot in the wrong place and makes it swing early or late, and a ball read too late (it
//! comes faster than the bot can see it) gets a late swing. On top of that the thumb is a little off: the stick's
//! angle wobbles and each press lands a few ticks either side of when the bot meant it. Nothing is rolled at contact:
//! the sim grades the press as it grades a person's.
//!
//! Deterministic: the jitter comes from the hands' own generator, seeded per match by the caller. The sim's RNG is
//! never touched, so netplay stays in sync and stock matches stay exact.

use super::View;
use super::eyes::{Seed, Sight};
use super::pad::{self, VirtualPad};
use crate::ball::V3;

/// What the bot means to do this tick: where to stand, and which shot to press when the ball comes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub to: Spot,
    /// The shot button (`pad::CROSS` topspin, `CIRCLE` slice, `TRIANGLE` lob).
    pub shot: u16,
    /// The stick to hold as it presses (court x, z; length up to 1): where the head aims the shot. `None`: the
    /// stick stays on the run.
    pub aim: Option<[f32; 2]>,
}

/// Where the bot means to stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    /// On its contact line where it reads the coming ball will cross it (square to the ball: taking it on the
    /// forehand or backhand side is the head's choice, given as `At`); the stick goes when no ball is coming.
    Read,
    /// There (game x, z).
    At([f32; 2]),
    /// Let the stick go.
    Still,
}

impl Default for Plan {
    /// Stand where the read says, topspin.
    fn default() -> Self {
        Plan {
            to: Spot::Read,
            shot: pad::CROSS,
            aim: None,
        }
    }
}

/// Where and when the bot reads the coming ball will reach its racket.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meet {
    /// Game x where the read ball crosses the bot's contact line (`AHEAD` in front of it).
    pub x: f32,
    /// Ticks from now until then.
    pub ticks: f32,
}

/// The bot's hands. One per bot per match.
#[derive(Clone, Debug)]
pub struct Hands {
    /// Press timing spread (ticks): each flight's press lands up to this many ticks early or late, mostly
    /// nearer.
    pub timing_jitter: f32,
    /// Stick angle spread (radians), the same way.
    pub angle_jitter: f32,
    seed: Seed,
    /// This flight's press: how many ticks off the bot's own aim it lands (drawn when the ball starts coming), and
    /// whether it has pressed.
    flight: Option<Swing>,
    /// The stick's wobble now, and the ticks it holds for.
    wobble: f32,
    hold: u32,
}

#[derive(Clone, Copy, Debug)]
struct Swing {
    off: i32,
    pressed: bool,
    /// The read ball has bounced on the bot's side, and the read ball's height motion the tick before (to see it).
    bounced: bool,
    fall: f32,
}

impl Hands {
    /// The press lands this many ticks before the ball reaches the racket at the sweet frame (the sim's timing
    /// grades count from the press).
    pub const SWEET: u32 = crate::serve::SWEET_FRAME as u32;
    /// The contact line runs this far (m) in front of the bot, toward the net.
    pub const AHEAD: f32 = 0.6;
    /// Share of its speed along the court the ball keeps through a bounce, as the bot expects it.
    pub const KEEP: f32 = 0.83;
    /// How the bot expects air drag to slow the ball: this much per tick, times its pace², along the court.
    pub const DRAG: f32 = 0.04;
    /// The thumb holds one stick wobble this many ticks.
    pub const HOLD: u32 = 8;
    /// Closer than this (m) to where it means to be: let the stick go; within `EASE` it pushes less.
    pub const THERE: f32 = 0.15;
    pub const EASE: f32 = 1.0;

    /// Hands at `skill` (0 worst, 1 best), their jitter seeded from `seed` (give each bot of each match its own,
    /// and not its eyes' seed).
    pub fn new(seed: u64, skill: f32) -> Hands {
        let skill = skill.clamp(0.0, 1.0);
        Hands::exact(seed).with_jitter(
            0.5 + 2.5 * (1.0 - skill),
            (2.0 + 13.0 * (1.0 - skill)).to_radians(),
        )
    }

    /// Hands with no jitter: every press lands when the bot means it, the stick goes where it aims.
    pub fn exact(seed: u64) -> Hands {
        Hands {
            timing_jitter: 0.0,
            angle_jitter: 0.0,
            seed: Seed(seed),
            flight: None,
            wobble: 0.0,
            hold: 0,
        }
    }

    pub fn with_jitter(self, timing: f32, angle: f32) -> Hands {
        Hands {
            timing_jitter: timing,
            angle_jitter: angle,
            ..self
        }
    }

    /// Works the pad for this tick from the view (the bot's own place), its eyes' `sight` (`delay`: the eyes' read
    /// delay, which the bot allows for) and `plan`. Rally only: serves and the time between points are the caller's.
    pub fn tick(
        &mut self,
        v: &View,
        sight: Option<&Sight>,
        delay: u32,
        plan: &Plan,
        pad: &mut VirtualPad,
    ) {
        self.tick_from(v, sight, delay, plan, v.me, pad);
    }

    /// F117: the same, timing the press for a bot standing at `from` rather than where it is now: it runs there
    /// (`plan.to`) and swings as the ball reaches that spot's contact line (a lob it runs back for).
    pub fn tick_from(
        &mut self,
        v: &View,
        sight: Option<&Sight>,
        delay: u32,
        plan: &Plan,
        from: V3,
        pad: &mut VirtualPad,
    ) {
        let Some(s) = sight.filter(|s| coming(v.me, s)) else {
            // the ball isn't coming (or not seen yet): the next one that comes is a new swing
            if sight.is_some() {
                self.flight = None;
            }
            self.stick(
                v,
                if let Spot::At(to) = plan.to {
                    Some(to)
                } else {
                    None
                },
                pad,
            );
            return;
        };
        let (jitter, seed) = (self.timing_jitter, &mut self.seed);
        let swing = self.flight.get_or_insert_with(|| Swing {
            off: (seed.spread() * jitter).round() as i32,
            pressed: false,
            bounced: false,
            fall: s.ball_vel[1],
        });
        // falling one tick (+y is down), rising the next, on the bot's half: it bounced
        swing.bounced |= s.ball[2] * v.me[2] > 0.0 && swing.fall > 0.0 && s.ball_vel[1] < 0.0;
        swing.fall = s.ball_vel[1];
        let (bounced, swing) = (swing.bounced, *swing);
        let meet = meet(from, s, delay, bounced);
        let to = match plan.to {
            Spot::Read => meet.map(|m| [m.x, v.me[2]]),
            Spot::At(to) => Some(to),
            Spot::Still => None,
        };
        self.stick(v, to, pad);
        // pressing when the read says the sweet frame is due, `off` ticks late (early when negative); a read that
        // comes in already past that presses at once, late
        let due = meet.is_some_and(|m| m.ticks <= Self::SWEET as f32 - swing.off as f32 + 0.5);
        // pressing: the stick goes to the aim, as a person points it where they hit
        if let (false, true, Some(aim)) = (swing.pressed, due, plan.aim) {
            pad.run(aim, v.flipped);
        }
        if !swing.pressed && due && pad.press(plan.shot) {
            self.flight.as_mut().unwrap().pressed = true;
        }
    }

    /// Pushes the stick toward `to`, its angle off by the thumb's wobble.
    fn stick(&mut self, v: &View, to: Option<[f32; 2]>, pad: &mut VirtualPad) {
        if self.hold == 0 {
            self.wobble = self.seed.spread() * self.angle_jitter;
            self.hold = Self::HOLD;
        }
        self.hold -= 1;
        let Some(to) = to else {
            pad.centre();
            return;
        };
        let d = [to[0] - v.me[0], to[1] - v.me[2]];
        let far = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if far < Self::THERE {
            pad.centre();
            return;
        }
        let push = (far / Self::EASE).min(1.0) / far;
        let (s, c) = self.wobble.sin_cos();
        pad.run(
            [(d[0] * c - d[1] * s) * push, (d[0] * s + d[1] * c) * push],
            v.flipped,
        );
    }
}

/// Whether the read ball is moving toward the bot's end.
fn coming(me: V3, s: &Sight) -> bool {
    s.ball_vel[2] * me[2] > 0.0
}

/// Where and when the read ball reaches the contact line `AHEAD` in front of a bot at `me`, by the bot's read `s`
/// (its eyes `delay` ticks behind): `None` when the ball isn't coming or is already past the line. Off the eyes'
/// bounce guess when the ball reads as bouncing first (a ground stroke: it keeps `KEEP` of its pace through the
/// bounce), else straight on from where it was seen (a volley, or a ball `bounced` already, up off its bounce).
pub fn meet(me: V3, s: &Sight, delay: u32, bounced: bool) -> Option<Meet> {
    if !coming(me, s) {
        return None;
    }
    let line = me[2] - me[2].signum() * Hands::AHEAD;
    let [vx, _, vz] = s.ball_vel;
    if (line - s.ball[2]) / vz <= 0.0 {
        return None;
    }
    let bounced_first = s
        .bounce
        .filter(|b| !bounced && b.at[1] * me[2] > 0.0 && (line - b.at[1]) / vz > 0.0);
    Some(match bounced_first {
        Some(b) => {
            // its pace at the bounce, slowed by the air from where it was seen, then what it keeps
            let pace =
                vz.abs() / (1.0 + Hands::DRAG * vz.abs() * (b.ticks + delay) as f32) * Hands::KEEP;
            let on = line - b.at[1];
            Meet {
                x: b.at[0] + vx / vz * on,
                ticks: b.ticks as f32 + carry(on.abs(), pace),
            }
        }
        None => {
            let on = line - s.ball[2];
            Meet {
                x: s.ball[0] + vx / vz * on,
                ticks: carry(on.abs(), vz.abs()) - delay as f32,
            }
        }
    })
}

/// Ticks a ball at `pace` (m/tick along the court) takes to cover `dist` m, slowed by the air as the bot expects.
fn carry(dist: f32, pace: f32) -> f32 {
    ((Hands::DRAG * dist).exp() - 1.0) / (Hands::DRAG * pace)
}
