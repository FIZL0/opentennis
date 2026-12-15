//! Sharing the court with a partner in a doubles rally: who takes the ball, and where the other one stands.
//!
//! Each partner keeps its own half of the court (left or right, from where it stood when the point started) and a
//! depth its style and the part of the point give it, nearer the net than in singles at the net and a little inside
//! the baseline at the back, as the stock computer players stand. When the opponents' ball comes, each human-like
//! partner reads it with its own eyes and makes a call: whichever of the two gets to the ball sooner and with less
//! running takes it; when one of them is close to it, the closer one; otherwise the sooner one. The call comes
//! from a read that can be late and a little wrong, so two partners can see a close ball differently; it is made again
//! as the read firms up, leaning toward the call already made so it doesn't flip back and forth. Then they watch each
//! other, as people do: one that called it but sees its partner nearer and already going, or already set, lets it go
//! for good, and one that left it but sees its partner standing well off it takes it after all. A partner that
//! called a ball it plainly can't get to lets it go rather than swing at air. The one that leaves the ball goes to
//! its own half and never runs at the same ball. A bot beside a person makes the same calls about the person.

use super::eyes::Sight;
use super::hands::Hands;
use super::style::{Phase, Style};
use crate::ball::V3;
use crate::lines::{BASELINE, DOUBLES_SIDELINE};

/// A partner's call on a coming ball.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    Mine,
    Yours,
}

/// How a player gets to the read ball: the first tick (from the read) it can meet it, how far it runs to, and whether
/// it gets there in time at all (when not: the ticks and run of its nearest try).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    /// Where it would stand to meet it (x, z).
    pub to: [f32; 2],
    pub ticks: f32,
    pub run: f32,
    pub in_time: bool,
}

/// One point of the read ball's flight on the team's half.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    at: [f32; 2],
    tick: u32,
    /// Low enough to hit: out of the air up to `VOLLEY_HIGH`, after the bounce up to `BOUNCED_HIGH`.
    hittable: bool,
}

/// The read ball flown on (gravity, a bounce as the bot expects one) over the team's half at the `end` (the sign of
/// its z), until it bounces a second time or leaves the court behind the team.
fn flight(s: &Sight, end: f32) -> Vec<Point> {
    const GRAVITY: f32 = 0.002_450;
    const RADIUS: f32 = 0.064;
    let (mut p, mut v) = (s.ball, s.ball_vel);
    let mut out = Vec::new();
    let mut up = false;
    for tick in 1..200u32 {
        v[1] += GRAVITY;
        p = [p[0] + v[0], p[1] + v[1], p[2] + v[2]];
        if p[2] * end > BASELINE + 3.0 {
            break;
        }
        if p[1] >= -RADIUS && v[1] > 0.0 {
            if up && p[2] * end > 0.0 {
                break;
            }
            up |= p[2] * end > 0.0;
            v = [v[0] * BOUNCE_KEEP, -v[1] * BOUNCE_UP, v[2] * BOUNCE_KEEP];
            continue;
        }
        let high = if up { BOUNCED_HIGH } else { VOLLEY_HIGH };
        if p[2] * end > 0.0 {
            out.push(Point { at: [p[0], p[2]], tick, hittable: -p[1] <= high });
        }
    }
    out
}

/// How the bot expects a ball to come up off its bounce (as `dials::HumanBot` does).
const BOUNCE_UP: f32 = 0.7;
const BOUNCE_KEEP: f32 = 0.83;
/// The highest ball (m) a player meets out of the air (an overhead) and after its bounce.
const VOLLEY_HIGH: f32 = 2.6;
const BOUNCED_HIGH: f32 = 1.4;
/// How fast a player runs (m/tick, as the bot expects of itself and its partner) and how far it reaches.
const RUN: f32 = 0.07;
const REACH: f32 = 0.8;

/// How a player at `p` (x, z) gets to the read ball's `points` (`delay`: how many ticks behind the read is), the way
/// the bot moves: across, to meet it where it crosses the player's contact line (`Hands::AHEAD` in front), or in
/// toward the net for one it can't take there, never back (a ball over its head is not its ball yet); with neither
/// in time, the hittable point it is nearest to anywhere, out of reach (the one nearer that is the better try). `None` when the ball comes nowhere on the team's half.
fn reach(p: [f32; 2], points: &[Point], end: f32, delay: u32) -> Option<Reach> {
    let stand = |q: &Point| [q.at[0], q.at[1] + end * Hands::AHEAD];
    let run = |q: &Point| {
        let to = stand(q);
        (((to[0] - p[0]).powi(2) + (to[1] - p[1]).powi(2)).sqrt() - REACH).max(0.0)
    };
    let ticks = |q: &Point| q.tick.saturating_sub(delay) as f32;
    let of = |q: &Point| Reach { to: stand(q), ticks: ticks(q), run: run(q), in_time: q.hittable && run(q) <= RUN * ticks(q) };
    let line = p[1] - end * Hands::AHEAD;
    let ahead = |q: &&Point| (q.at[1] - line) * end <= 0.0;
    let crossing = points.iter().find(|q| !ahead(q)).map(of);
    let nearest = points.iter().filter(|q| q.hittable).min_by(|a, b| run(a).total_cmp(&run(b))).map(of);
    crossing
        .filter(|r| r.in_time)
        .or_else(|| points.iter().filter(ahead).map(of).find(|r| r.in_time))
        .or_else(|| nearest.or_else(|| points.last().map(of)).map(|r| Reach { in_time: false, ..r }))
}

/// The call on a ball both partners could take, from how each gets to it (`me` with `bias` metres added to its run:
/// the bot's own misjudgement for this ball): the one that gets there at all; the one sooner and with less running;
/// the closer one while either is close (`CLOSE`); otherwise the sooner one, and on a tie the closer.
pub fn call(me: Reach, mate: Reach, bias: f32) -> Call {
    const CLOSE: f32 = 2.5;
    const TIE: f32 = 4.0;
    let mine = |yes: bool| if yes { Call::Mine } else { Call::Yours };
    let run = (me.run + bias).max(0.0);
    if me.in_time != mate.in_time {
        return mine(me.in_time);
    }
    if !me.in_time {
        return mine(run <= mate.run);
    }
    if me.ticks < mate.ticks && run < mate.run {
        return Call::Mine;
    }
    if mate.ticks < me.ticks && mate.run < run {
        return Call::Yours;
    }
    if run < CLOSE || mate.run < CLOSE || (me.ticks - mate.ticks).abs() < TIE {
        return mine(run <= mate.run);
    }
    mine(me.ticks < mate.ticks)
}

/// A partner's side of the court sharing: its half, its call on the coming ball, and what it sees its partner doing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Share {
    /// Its half across the court (the sign of x), from where it stood as the point started.
    side: f32,
    pub call: Option<Call>,
    /// The call is settled by what it saw its partner do: it no longer calls again on this ball.
    settled: bool,
    /// How it gets to the ball, as of its last call.
    mine: Option<Reach>,
    /// The bot's misjudgement of its own run on this ball (m), drawn as the call is made.
    bias: f32,
    /// Where the partner stood the tick before, and for how many ticks it hasn't moved toward the ball.
    mate_was: Option<[f32; 2]>,
    idle: u32,
}

impl Share {
    /// A partner that called the ball lets it go once the other is this much (m) nearer where it is going, and going
    /// there too.
    pub const YIELD: f32 = 1.0;
    /// A partner that left the ball goes for it after all once the other hasn't moved toward it for this many ticks
    /// (and is `OUT` of reach, further than it is).
    pub const WAIT: u32 = 8;
    /// Closing slower than this (m/tick) is not moving for it.
    const CLOSING: f32 = 0.02;
    /// The partner swapped halves with it once it is this far (m) over on its side.
    const SWAPPED: f32 = 2.0;
    /// Calling again as the ball comes, it keeps its call unless the other way is better by this much run (m).
    pub const STICK: f32 = 0.5;
    /// A partner standing this far (m) or more from its point on the ball, and not moving for it, isn't going to get it.
    pub const OUT: f32 = 1.5;
    /// Further than this (m) from a ball it can't get to in time, it doesn't swing.
    pub const HOPELESS: f32 = 1.5;
    /// A partner within this (m) of its own point on the ball is set for it.
    pub const SET: f32 = 0.3;
    /// The most the bot misjudges its own run on a ball (m).
    pub const BIAS: f32 = 0.4;

    /// Before the serve: its half is the one it stands on.
    pub fn start(&mut self, me: V3) {
        *self = Share { side: if me[0] < 0.0 { -1.0 } else { 1.0 }, ..Share::default() };
    }

    /// Its ball is out of its reach: it won't get there in time and is more than `HOPELESS` metres off. A player
    /// doesn't swing at air; it lets the ball go.
    pub fn hopeless(&self) -> bool {
        self.mine.is_some_and(|r| !r.in_time && r.run > Self::HOPELESS)
    }

    /// Its half across the court (−1 or 1): the one it started the point on, swapped once its partner `mate` stands
    /// clearly on that one and it on the other.
    pub fn side(&mut self, me: V3, mate: V3) -> f32 {
        if self.side == 0.0 {
            self.side = if me[0] < mate[0] { -1.0 } else { 1.0 };
        }
        if (me[0] - mate[0]) * self.side < -Self::SWAPPED {
            self.side = -self.side;
        }
        self.side
    }

    /// One rally tick: the bot at `me`, its partner at `mate`, the ball as it reads it (`sight`, `delay` ticks behind)
    /// and whether it has a read of it coming (`read`); `draw` is a fresh -1..1 draw for its misjudgement. The ball
    /// going away (or not seen) clears the call; with a read and no call it makes one; with a call it watches its
    /// partner. Returns the call (`None`: no ball coming to the team yet).
    pub fn tick(&mut self, me: V3, mate: V3, sight: Option<&Sight>, read: bool, delay: u32, draw: f32) -> Option<Call> {
        let end = if me[2] < 0.0 { -1.0 } else { 1.0 };
        let Some(s) = sight.filter(|s| s.ball_vel[2] * end > 0.0) else {
            (self.call, self.settled, self.mine, self.mate_was, self.idle) = (None, false, None, None, 0);
            return None;
        };
        if !read && self.call.is_none() {
            return None;
        }
        let points = flight(s, end);
        let (Some(mine), Some(theirs)) = (reach([me[0], me[2]], &points, end, delay), reach([mate[0], mate[2]], &points, end, delay)) else {
            return self.call;
        };
        self.mine = Some(mine);
        // how far the partner moved toward a spot since the tick before
        let at = [mate[0], mate[2]];
        let was = self.mate_was.replace(at);
        let closing = |to: [f32; 2]| {
            was.map(|was| {
                let d = [to[0] - at[0], to[1] - at[1]];
                let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
                ((at[0] - was[0]) * d[0] + (at[1] - was[1]) * d[1]) / len
            })
        };
        let from = |p: [f32; 2], to: [f32; 2]| ((to[0] - p[0]).powi(2) + (to[1] - p[1]).powi(2)).sqrt();
        if self.call.is_none() {
            self.bias = draw * Self::BIAS;
        }
        if !self.settled {
            // the read firms up as the ball comes: it calls again, keeping its call unless the other way is clearly better
            let stick = match self.call {
                Some(Call::Mine) => -Self::STICK,
                Some(Call::Yours) => Self::STICK,
                None => 0.0,
            };
            self.call = Some(call(mine, theirs, self.bias + stick));
        }
        match self.call {
            Some(Call::Mine) => {
                // its partner nearer where it is going and going there too, or set already for its own ball
                let going = from(at, mine.to) + Self::YIELD < from([me[0], me[2]], mine.to) && closing(mine.to).is_some_and(|c| c > Self::CLOSING);
                let set = theirs.in_time && theirs.run < Self::SET && theirs.run + Self::YIELD < mine.run;
                if going || set {
                    (self.call, self.settled, self.idle) = (Some(Call::Yours), true, 0);
                }
            }
            Some(Call::Yours) => {
                self.idle = if closing(theirs.to).is_some_and(|c| c > Self::CLOSING) || theirs.run <= 0.0 { 0 } else { self.idle + 1 };
                if self.idle >= Self::WAIT && theirs.run > Self::OUT && mine.run < theirs.run {
                    (self.call, self.settled) = (Some(Call::Mine), true);
                }
            }
            None => {}
        }
        self.call
    }
}

/// How far from the net (m) a doubles player of `style` stands in `phase`: at the net a little further back than in
/// singles (it shares the net with no one but has the lob to cover), at the back a little inside the baseline.
pub fn depth(style: Style, phase: Phase) -> f32 {
    match (style, phase) {
        (Style::NetRusher, Phase::AtNet) => 3.8,
        (_, Phase::AtNet) => 4.3,
        (_, Phase::Serving | Phase::Returning) => style.depth(phase),
        (Style::NetRusher, _) => BASELINE - 1.2,
        (Style::AllCourt, _) => BASELINE - 0.8,
        (Style::Baseliner, _) => BASELINE - 0.3,
        (Style::Counterpuncher, _) => BASELINE + 0.3,
    }
}

/// Where across its half a doubles player stands (m from the centre line), before leaning toward the ball.
pub const MIDDLE: f32 = DOUBLES_SIDELINE / 2.0 - 0.1;
/// How much of the opponent's x it leans with.
pub const LEAN: f32 = 0.2;

/// Its spot (x, z) between shots: the middle of its half `side` (the sign of x) at `depth` on its end `end` (the sign
/// of its z), leaning a little toward where the opponent hits from (`them_x`).
pub fn cover(side: f32, end: f32, depth: f32, them_x: f32) -> [f32; 2] {
    let x = (side * MIDDLE + LEAN * them_x).clamp(-DOUBLES_SIDELINE, DOUBLES_SIDELINE);
    [x, end * depth]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(ticks: f32, run: f32) -> Reach {
        Reach { to: [0.0; 2], ticks, run, in_time: true }
    }

    #[test]
    fn the_nearer_and_sooner_one_takes_it() {
        assert_eq!(call(r(20.0, 1.0), r(30.0, 3.0), 0.0), Call::Mine);
        assert_eq!(call(r(30.0, 3.0), r(20.0, 1.0), 0.0), Call::Yours);
        // close to it: the closer, even if a little later
        assert_eq!(call(r(25.0, 1.0), r(22.0, 2.0), 0.0), Call::Mine);
        // both far: the sooner
        assert_eq!(call(r(40.0, 3.0), r(20.0, 2.9), 0.0), Call::Yours);
        // one can't get there in time
        assert_eq!(call(Reach { in_time: false, ..r(10.0, 0.5) }, r(30.0, 2.0), 0.0), Call::Yours);
    }

    #[test]
    fn the_two_calls_agree_without_misjudgement() {
        let a = r(24.0, 1.4);
        let b = r(26.0, 1.6);
        assert_ne!(call(a, b, 0.0), call(b, a, 0.0));
    }

    fn sight(ball: V3, vel: V3) -> Sight {
        Sight { ball, ball_vel: vel, bounce: None }
    }

    #[test]
    fn one_calls_it_and_the_other_leaves_it() {
        // a ball coming to the +z end down the right: the right-hand partner takes it, the left leaves it
        let s = sight([2.0, -1.5, -4.0], [0.0, -0.03, 0.3]);
        let (right, left) = ([2.5, 0.0, 10.0], [-2.5, 0.0, 10.0]);
        let (mut a, mut b) = (Share::default(), Share::default());
        a.start(right);
        b.start(left);
        assert_eq!(a.tick(right, left, Some(&s), true, 0, 0.0), Some(Call::Mine));
        assert_eq!(b.tick(left, right, Some(&s), true, 0, 0.0), Some(Call::Yours));
        // going away: no call
        let back = sight([2.0, -1.5, 8.0], [0.0, -0.03, -0.3]);
        assert_eq!(a.tick(right, left, Some(&back), true, 0, 0.0), None);
    }

    #[test]
    fn it_takes_a_ball_its_partner_leaves_standing() {
        // a slow ball down the left: the partner at the net could meet it sooner, but stands still (a person who
        // doesn't move) well off it; the one at the back, nearer its own point on it, goes for it once it sees that
        let s = sight([-3.0, -1.5, -4.0], [0.0, -0.03, 0.12]);
        let (me, mate) = ([1.5, 0.0, 11.0], [2.5, 0.0, 4.3]);
        let mut a = Share::default();
        a.start(me);
        assert_eq!(a.tick(me, mate, Some(&s), true, 0, 0.0), Some(Call::Yours));
        let mut ball = s;
        let mut got = None;
        for _ in 0..Share::WAIT + 2 {
            ball.ball[1] += ball.ball_vel[1];
            ball.ball[2] += ball.ball_vel[2];
            got = a.tick(me, mate, Some(&ball), true, 0, 0.0);
        }
        assert_eq!(got, Some(Call::Mine));
    }

    #[test]
    fn a_called_ball_goes_to_a_partner_already_on_it() {
        let s = sight([0.0, -1.5, -4.0], [0.0, -0.03, 0.2]);
        let (me, mut mate) = ([3.0, 0.0, 10.0], [-3.5, 0.0, 10.0]);
        let mut a = Share::default();
        a.start(me);
        assert_eq!(a.tick(me, mate, Some(&s), true, 0, 0.0), Some(Call::Mine));
        let mut ball = s;
        let mut got = None;
        for _ in 0..16 {
            ball.ball[2] += 0.2;
            mate[0] += 0.2;
            got = a.tick(me, mate, Some(&ball), true, 0, 0.0);
        }
        assert_eq!(got, Some(Call::Yours));
    }

    #[test]
    fn cover_is_the_middle_of_its_half() {
        assert_eq!(cover(-1.0, 1.0, 4.3, 0.0), [-MIDDLE, 4.3]);
        let [x, z] = cover(1.0, -1.0, 11.0, 2.0);
        assert!((x - (MIDDLE + 0.4)).abs() < 1e-5 && z == -11.0);
    }
}
