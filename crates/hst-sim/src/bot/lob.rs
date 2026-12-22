//! F117: a ball over the bot's head. A player at the net who sees a lob climb over their reach doesn't wait for a
//! volley that never comes: they turn and run back, and either take it overhead once it has dropped into reach, or let
//! it bounce and play it as it comes down. `Retreat` is that: from the bot's read of the ball it tells whether the
//! ball will pass over its contact line out of reach before bouncing on its half, and where (and when) to meet it
//! instead. Once a flight reads as over its head, the bot keeps chasing that flight until it plays it or the ball goes
//! the other way.
//!
//! The meet comes from flying the seen ball on to the bounce its eyes read (`Flight`), so a misread bounce sends it
//! to the wrong place, as it would a person.

use super::eyes::Sight;
use super::hands::Hands;
use crate::ball::V3;
use crate::lines::{BASELINE, DOUBLES_SIDELINE};

/// The ball's radius: it bounces when its centre is this high (as `eyes`).
const RADIUS: f32 = 0.064;
/// It flies the ball on no further than this many ticks.
const HORIZON: u32 = 400;

/// Where the bot means to meet a ball that goes over its head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meet {
    /// Where it stands to play it (game x, z): `Hands::AHEAD` behind the meet point.
    pub stand: [f32; 2],
    /// Ticks from now until the ball gets there.
    pub ticks: u32,
    /// Overhead, out of the air (else after the bounce).
    pub smash: bool,
}

/// One bot's watch for balls over its head. One per bot per match.
#[derive(Clone, Copy, Debug, Default)]
pub struct Retreat {
    /// This flight reads as over its head: it chases it until it is played or goes away.
    chasing: bool,
    /// The meet it last read, kept while its eyes have no bounce to go by (just off the bounce).
    last: Option<Meet>,
}

impl Retreat {
    /// A ball crossing the contact line higher than this (m) before its bounce is out of reach: the top of the
    /// overhead window, a little under the tallest player's (they reach about 3.0–3.2 m).
    pub const OVER: f32 = 3.0;
    /// It takes an overhead out of the air at this height (m), the middle of the window, running back to it.
    pub const SMASH: f32 = 2.7;
    /// It meets a bounced ball no higher than this (m).
    pub const REACH: f32 = 1.4;
    /// How fast it expects to run back (m/tick, about 4 m/s: a turn and a backward run, slower than going forward).
    pub const RUN: f32 = 0.07;
    /// Ticks a turn costs before the run back gets going.
    pub const TURN: f32 = 8.0;
    /// A bounce read this far (m) past the baseline or the doubles sideline is out: it lets the ball go.
    pub const OUT: f32 = 0.3;

    /// This tick's chase from the bot at `me` and its read `s` (`delay`: the eyes' read delay; `bounced`: it saw the
    /// ball bounce on its half). `None` when the ball isn't going over its head (or not any more).
    pub fn look(&mut self, me: V3, s: Option<&Sight>, delay: u32, bounced: bool) -> Option<Meet> {
        let Some(s) = s.filter(|s| s.ball_vel[2] * me[2] > 0.0) else {
            *self = Retreat::default();
            return None;
        };
        if !self.chasing {
            self.chasing = !bounced && over_reach(me, s, delay);
        }
        if !self.chasing {
            return None;
        }
        let kept = self.last.filter(|m| m.ticks > 1).map(|m| Meet { ticks: m.ticks - 1, ..m });
        self.last = if s.bounce.is_some() { meet(me, s, delay, bounced) } else { kept };
        if self.last.is_none() {
            self.chasing = false;
        }
        self.last
    }

    pub fn chasing(&self) -> bool {
        self.chasing
    }
}

/// Whether the read ball `s` (its eyes `delay` ticks behind) will cross the contact line of a bot at `me` higher
/// than `Retreat::OVER`, before it bounces, and come down inside the court on its half behind the bot.
pub fn over_reach(me: V3, s: &Sight, delay: u32) -> bool {
    let line = me[2] - me[2].signum() * Hands::AHEAD;
    let Some(mut f) = Flight::new(s, delay, false) else {
        return false;
    };
    if !lands_behind(me, line, s) {
        return false;
    }
    loop {
        let was = f.p;
        if !f.step() || f.up {
            return false;
        }
        if (was[2] - line) * (f.p[2] - line) <= 0.0 {
            return -f.p[1] > Retreat::OVER;
        }
    }
}

/// Whether the eyes read the ball bouncing behind the bot's contact line `line` and inside the court (a hard drive
/// that only flies high for a moment reads as bouncing in front of it).
fn lands_behind(me: V3, line: f32, s: &Sight) -> bool {
    s.bounce.is_some_and(|b| {
        b.at[1] * me[2].signum() > line.abs() && b.at[1].abs() <= BASELINE + Retreat::OUT && b.at[0].abs() <= DOUBLES_SIDELINE + Retreat::OUT
    })
}

/// Where to meet the read ball `s`: the first point on its way down out of the air in the overhead window it can get
/// to in time, else the first point after the bounce below `Retreat::REACH`; failing both, the last point before the
/// second bounce. `None` once it is past the bot or bounces twice before the bot can do anything.
pub fn meet(me: V3, s: &Sight, delay: u32, bounced: bool) -> Option<Meet> {
    let back = me[2].signum();
    let mut f = Flight::new(s, delay, bounced)?;
    let mut last = None;
    while f.step() {
        let p = f.p;
        let ticks = f.t.saturating_sub(delay);
        if ticks == 0 || p[2] * me[2] <= 0.0 {
            continue;
        }
        let stand = [p[0], p[2] + back * Hands::AHEAD];
        let far = ((stand[0] - me[0]).powi(2) + (stand[1] - me[2]).powi(2)).sqrt();
        let can = far <= Retreat::RUN * (ticks as f32 - Retreat::TURN).max(0.0);
        let height = -p[1];
        let falling = f.v[1] > 0.0;
        if !f.up && falling && (Retreat::REACH..=Retreat::SMASH).contains(&height) {
            if can {
                return Some(Meet { stand, ticks, smash: true });
            }
        } else if f.up && height <= Retreat::REACH {
            last = Some(Meet { stand, ticks, smash: false });
            if can {
                return last;
            }
        }
    }
    last
}

/// The read ball flown on as the bot expects it: from where it saw it, with the one steady pull (gravity, the air,
/// the spin) that takes it to the bounce its eyes read, then up off that bounce as it expects
/// (`dials::HumanBot::BOUNCE_UP`, `BOUNCE_KEEP`) to its next one. So the meet carries the eyes' misjudgement.
struct Flight {
    p: V3,
    v: V3,
    pull: V3,
    /// Steps flown, and the step it lands on next.
    t: u32,
    lands: u32,
    /// It has bounced (on its way up or down off the bounce, until it lands again).
    up: bool,
}

impl Flight {
    /// The flight of `s` (its eyes `delay` ticks behind; `bounced`: it bounced already, so the read bounce is its
    /// next one); `None` without a read bounce.
    fn new(s: &Sight, delay: u32, bounced: bool) -> Option<Flight> {
        let b = s.bounce?;
        let lands = b.ticks + delay;
        if lands == 0 {
            return None;
        }
        // flown a step at a time (motion, then place), `lands` steps reach the bounce at a steady pull
        let n = lands as f32;
        let fit = |from: f32, v: f32, to: f32| 2.0 * (to - from - v * n) / (n * (n + 1.0));
        let pull = [fit(s.ball[0], s.ball_vel[0], b.at[0]), fit(s.ball[1], s.ball_vel[1], -RADIUS), fit(s.ball[2], s.ball_vel[2], b.at[1])];
        Some(Flight { p: s.ball, v: s.ball_vel, pull, t: 0, lands, up: bounced })
    }

    /// One tick on; `false` once it lands after its bounce (or flies on too long to matter).
    fn step(&mut self) -> bool {
        self.t += 1;
        let v = &mut self.v;
        *v = [v[0] + self.pull[0], v[1] + self.pull[1], v[2] + self.pull[2]];
        self.p = [self.p[0] + v[0], self.p[1] + v[1], self.p[2] + v[2]];
        if self.t == self.lands {
            if self.up {
                return false;
            }
            use super::dials::HumanBot;
            self.up = true;
            *v = [v[0] * HumanBot::BOUNCE_KEEP, -v[1] * HumanBot::BOUNCE_UP, v[2] * HumanBot::BOUNCE_KEEP];
            self.p[1] = -RADIUS;
        } else if self.up && self.t > self.lands && self.p[1] >= -RADIUS && v[1] > 0.0 {
            return false;
        }
        self.t < HORIZON
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot::eyes::Bounce;

    /// A lob over a bot at the net, as the stock player hits them: on its way up, 3.2 m high, 4 m short of the net,
    /// bouncing 10 m in.
    fn lob() -> Sight {
        Sight { ball: [0.0, -3.2, -4.1], ball_vel: [0.0, -0.15, 0.28], bounce: Some(Bounce { at: [0.0, 10.0], ticks: 66, error: 0.0 }) }
    }

    #[test]
    fn a_lob_over_a_net_player_is_chased_back() {
        let me = [0.0, 0.0, 3.0];
        assert!(over_reach(me, &lob(), 4));
        let m = meet(me, &lob(), 4, false).expect("a meet");
        assert!(m.stand[1] > me[2] + 3.0, "{m:?}");
        // the same ball at a player on the baseline isn't over its head
        assert!(!over_reach([0.0, 0.0, 12.0], &lob(), 4));
        // nor a ball read to bounce in front of the bot
        let short = Sight { bounce: Some(Bounce { at: [0.0, 2.0], ticks: 40, error: 0.0 }), ..lob() };
        assert!(!over_reach(me, &short, 4));
    }

    #[test]
    fn a_lob_going_long_is_let_go() {
        let long = Sight { bounce: Some(Bounce { at: [0.0, 13.5], ticks: 80, error: 0.0 }), ..lob() };
        assert!(!over_reach([0.0, 0.0, 3.0], &long, 4));
    }

    #[test]
    fn the_chase_holds_for_the_flight_and_ends_when_it_goes_away() {
        let mut r = Retreat::default();
        assert!(r.look([0.0, 0.0, 3.0], Some(&lob()), 4, false).is_some());
        // further back, the same flight is no longer over its head, but it keeps chasing it
        assert!(r.look([0.0, 0.0, 6.0], Some(&lob()), 4, false).is_some());
        let away = Sight { ball_vel: [0.0, -0.1, -0.2], ..lob() };
        assert!(r.look([0.0, 0.0, 6.0], Some(&away), 4, false).is_none());
        assert!(!r.chasing());
    }
}
