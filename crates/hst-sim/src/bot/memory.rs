//! A pad bot's memory: the opponent's habits, learnt during the match from what the bot saw of the ball and the
//! opponent (never their pad).
//!
//! Each tick `Memory::watch` takes the `View` and where the opponent stands. It notices hits (the ball turning
//! round), bounces and serves, and keeps count of:
//! - where the opponent is when each kind of the bot's shot reaches them (they stay back, run round, rush the net);
//! - from each lane they hit from, where on the bot's half their ball lands (cross-court or down the line);
//! - from each side they serve from, where their serve lands.
//!
//! It forgets nothing within a match (plain counts and averages, every ball weighs the same) and starts empty: one
//! `Memory` per bot per match. `habits()` hands what it has learnt to the head, which scores targets with it;
//! `lean()` says where to stand while the opponent is about to hit, toward where they usually put it, so the bot gets
//! a head start on the usual ball and is caught out by the unusual one.
//!
//! Everything is kept in the bot's frame (`head::frame`), so changing ends keeps what it learnt.

use super::eyes::Sight;
use super::head::{Habits, Shot, frame, lane};
use super::{Moment, View};
use crate::ball::V3;
use crate::lines::{BASELINE, SERVICE_LINE};

/// A ball's motion along the court below this (m/tick) is no direction: held, rolling dead, tossed.
const STILL: f32 = 0.01;

/// A running average of court spots (bot's frame).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Tally {
    sum: [f32; 2],
    n: u32,
}

impl Tally {
    fn add(&mut self, p: [f32; 2]) {
        self.sum = [self.sum[0] + p[0], self.sum[1] + p[1]];
        self.n += 1;
    }

    fn mean(&self) -> Option<[f32; 2]> {
        (self.n > 0).then(|| [self.sum[0] / self.n as f32, self.sum[1] / self.n as f32])
    }
}

/// Which way the ball is going along the court, as the bot sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    ToMe,
    ToThem,
}

/// The opponent's ball on its way to the bot, not yet placed: where it came from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum From {
    /// A rally ball hit from this lane (bot's frame).
    Lane(usize),
    /// A serve from this side (0: the server's x < 0 in the bot's frame, 1: > 0).
    Serve(usize),
}

/// Where the bot means to stand while the opponent is about to hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lean {
    /// Game x, z.
    pub at: [f32; 2],
    /// How much it trusts the habit (0..1): how far it shifted off the middle toward it.
    pub sure: f32,
}

/// The bot's memory. One per bot per match, empty at the start.
#[derive(Clone, Debug, Default)]
pub struct Memory {
    habits: Habits,
    /// Per `Shot` (its order in `Shot::ALL`): where the opponent was when that shot of the bot's reached them.
    after: [Tally; 5],
    /// Per lane the opponent hit from: where on the bot's half the ball landed.
    replies: [Tally; 3],
    /// Per side the opponent served from: where the serve landed.
    serves: [Tally; 2],
    /// Of the opponent's rally hits after a shot of the bot's: how many they played from the net, of how many.
    at_net: [u32; 2],
    /// The ball the tick before (where it was, how it moved), to see where a volleyed ball was headed.
    before: Option<(V3, V3)>,
    /// The shot the bot means to play next (`played`), and the one its last hit was.
    meant: Option<Shot>,
    mine: Option<Shot>,
    /// This point's ball as the bot follows it.
    way: Option<Way>,
    pending: Option<From>,
    fall: f32,
    /// The opponent serves this point and hasn't yet.
    their_serve: bool,
}

impl Memory {
    /// After this many of the same habit seen, the bot leans halfway to it; the more it has seen, the more it leans.
    pub const TRUST: f32 = 2.0;

    pub fn new() -> Memory {
        Memory::default()
    }

    /// What it has learnt, for the head (`head::Situation::habits`).
    pub fn habits(&self) -> &Habits {
        &self.habits
    }

    /// Tells the memory which shot the bot is about to play (the head's pick); its next hit is counted as that.
    pub fn played(&mut self, shot: Shot) {
        self.meant = Some(shot);
    }

    /// How many rally balls it has seen the opponent hit from `lane` (bot's frame), and where they landed on
    /// average (bot's frame).
    pub fn replies_from(&self, lane: usize) -> (u32, Option<[f32; 2]>) {
        let t = self.replies[lane.min(2)];
        (t.n, t.mean())
    }

    /// How often the opponent rushes the net: of their rally balls after a shot of the bot's, how many they hit
    /// from inside their service line, and that share (0 with none seen).
    pub fn net_rushes(&self) -> (u32, f32) {
        let [n, of] = self.at_net;
        (n, if of == 0 { 0.0 } else { n as f32 / of as f32 })
    }

    /// How many serves it has seen from `side` (0: server at x < 0 in the bot's frame, 1: x > 0) and where they
    /// landed on average (bot's frame).
    pub fn serves_from(&self, side: usize) -> (u32, Option<[f32; 2]>) {
        let t = self.serves[side.min(1)];
        (t.n, t.mean())
    }

    /// Takes this tick's view and where the opponent stands (game x, y, z), and learns from what it shows.
    pub fn watch(&mut self, v: &View, them: V3) {
        match v.moment {
            Moment::Between => {
                self.forget_point();
                return;
            }
            Moment::Serve => {
                // a new point: nothing in flight carries over
                if self.their_serve != !v.serving || self.way.is_some() {
                    self.forget_point();
                }
                self.their_serve = !v.serving;
            }
            Moment::Rally => {}
        }
        let mine = v.ball[2] * v.me[2] > 0.0;
        // falling one tick (+y is down), rising the next, on the bot's half: the opponent's ball landed
        if mine && self.fall > 0.0 && v.ball_vel[1] < 0.0 {
            self.place(v, [v.ball[0], v.ball[2]]);
        }
        self.fall = v.ball_vel[1];
        let before = self.before.replace((v.ball, v.ball_vel));
        let way = if v.ball_vel[2].abs() < STILL {
            None
        } else if v.ball_vel[2] * v.me[2] > 0.0 {
            Some(Way::ToMe)
        } else {
            Some(Way::ToThem)
        };
        let Some(way) = way else { return };
        match (self.way, way) {
            (Some(Way::ToMe), Way::ToThem) => {
                // the bot hit it: a ball of theirs not yet placed was taken out of the air; count it where it was
                // headed as it came (at the bot's baseline), not where the bot happened to meet it
                if let Some((b, bv)) = before.filter(|(_, bv)| bv[2].abs() >= STILL) {
                    let end = v.me[2].signum() * BASELINE;
                    let t = ((end - b[2]) / bv[2]).max(0.0);
                    self.place(v, [b[0] + bv[0] * t, end]);
                }
                self.mine = self.meant.take();
            }
            (Some(Way::ToThem), Way::ToMe) | (None, Way::ToMe) => self.their_hit(v, them),
            _ => {}
        }
        self.way = Some(way);
    }

    /// Where to stand while the opponent is about to hit: toward where they usually put it from where they will
    /// hit it, by `sight` (what the bot's eyes show of the ball now; a ball still read going to the opponent counts
    /// as not yet hit). On their serve, toward where they usually serve from that side. `None` when it has seen
    /// nothing of the kind, or the ball is coming at the bot.
    pub fn lean(&self, v: &View, them: V3, sight: Option<&Sight>) -> Option<Lean> {
        let (tally, depth) = match v.moment {
            Moment::Serve if !v.serving => (self.serves[serve_side(v.me, them)], v.me[2]),
            Moment::Rally => {
                let s = sight?;
                if s.ball_vel[2] * v.me[2] >= 0.0 || s.ball_vel[2].abs() < STILL {
                    return None;
                }
                // where the ball will be as it gets to the opponent's depth: the lane they hit from
                let t = (them[2] - s.ball[2]) / s.ball_vel[2];
                let x = s.ball[0] + s.ball_vel[0] * t.max(0.0);
                (self.replies[lane(frame(v.me, [x, them[2]])[0])], v.me[2])
            }
            _ => return None,
        };
        let usual = tally.mean()?;
        let sure = tally.n as f32 / (tally.n as f32 + Self::TRUST);
        let x = frame(v.me, [usual[0] * sure, 0.0])[0];
        Some(Lean { at: [x, depth], sure })
    }

    /// The opponent hit (or served) the ball toward the bot: note where they were for the bot's last shot and
    /// where they hit from.
    fn their_hit(&mut self, v: &View, them: V3) {
        let at = frame(v.me, [them[0], them[2]]);
        if let Some(shot) = self.mine.take() {
            if !self.their_serve {
                self.at_net[0] += u32::from(at[1].abs() < SERVICE_LINE);
                self.at_net[1] += 1;
            }
            let t = &mut self.after[index(shot)];
            t.add(at);
            self.habits.set_after(shot, t.mean().unwrap());
        }
        self.pending = Some(if self.their_serve {
            self.their_serve = false;
            From::Serve(serve_side(v.me, them))
        } else {
            From::Lane(lane(at[0]))
        });
    }

    /// The opponent's ball reached the bot's half at `p` (game x, z): count where it went.
    fn place(&mut self, v: &View, p: [f32; 2]) {
        let Some(from) = self.pending.take() else { return };
        let to = frame(v.me, p);
        match from {
            From::Lane(l) => {
                self.replies[l].add(to);
                self.habits.add_reply(l, lane(to[0]));
            }
            From::Serve(side) => self.serves[side].add(to),
        }
    }

    fn forget_point(&mut self) {
        self.before = None;
        self.way = None;
        self.pending = None;
        self.mine = None;
        self.meant = None;
        self.fall = 0.0;
        self.their_serve = false;
    }
}

fn index(shot: Shot) -> usize {
    Shot::ALL.iter().position(|&s| s == shot).unwrap()
}

/// The side an opponent at `them` serves from, in the bot's frame (0: x < 0, 1: x > 0).
fn serve_side(me: V3, them: V3) -> usize {
    usize::from(frame(me, [them[0], them[2]])[0] > 0.0)
}
