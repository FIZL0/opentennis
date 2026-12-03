//! A pad bot's head: picks the shot and where to put it, the way a player thinks about it as the ball comes. It
//! weighs every shot type (topspin, slice, lob, drop, smash) against a spread of targets on the other half and
//! scores each from what a person on court knows: how and where it reads it will meet the ball (its eyes'
//! `Sight`, never the true ball), where it and the opponent stand, the score, and the opponent's habits (what they
//! tend to do, `Habits`; empty until the bot has learnt some).
//!
//! A target scores well when the opponent can't get to the ball's path in time (the open court), when the shot
//! suits the ball (a high ball near the net is a smash, a low one is no topspin drive), and badly when it is close
//! to a line (more so on a big point: people play safer then). With the tactics depth at `NextBall` the head also
//! thinks one ball on: a ball that drags the opponent wide or deep sets up an open court for the next one, and a
//! target whose usual reply comes back where the bot isn't loses some of its shine.
//!
//! No randomness here: the head picks the best it sees; its misjudgements come from its eyes and its misses from
//! its hands. The court is seen from the bot's end (`frame`), so the same thinking works from either end.

use super::eyes::Sight;
use super::hands::{Hands, Plan, Spot};
use super::pad;
use crate::ball::V3;
use crate::lines::{BASELINE, SERVICE_LINE, SINGLES_SIDELINE};

/// The kinds of shot the head chooses between.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shot {
    /// ✕: the drive.
    Topspin,
    /// ○: the safer, lower, slower one.
    Slice,
    /// △: high and deep, over a player at the net.
    Lob,
    /// ○ played short, just over the net.
    Drop,
    /// ✕ on a high ball: the overhead.
    Smash,
}

impl Shot {
    pub const ALL: [Shot; 5] = [Shot::Topspin, Shot::Slice, Shot::Lob, Shot::Drop, Shot::Smash];

    /// The pad button that plays it (`pad::CROSS` …).
    pub fn button(self) -> u16 {
        match self {
            Shot::Topspin | Shot::Smash => pad::CROSS,
            Shot::Slice | Shot::Drop => pad::CIRCLE,
            Shot::Lob => pad::TRIANGLE,
        }
    }

    fn index(self) -> usize {
        self as usize
    }

    /// How fast the bot expects it to travel along the court (m/tick).
    fn pace(self) -> f32 {
        match self {
            Shot::Topspin => 0.36,
            Shot::Slice => 0.28,
            Shot::Lob => 0.17,
            Shot::Drop => 0.18,
            Shot::Smash => 0.55,
        }
    }

    /// How far (m) its bounce strays from where it was aimed, as the bot expects, from a comfortable ball.
    fn spread(self) -> f32 {
        match self {
            Shot::Topspin => 0.6,
            Shot::Slice => 0.5,
            Shot::Lob => 0.9,
            Shot::Drop => 0.6,
            Shot::Smash => 0.6,
        }
    }

    /// Whether it flies over a player's reach on the way (only its bounce can be got to).
    fn high(self) -> bool {
        matches!(self, Shot::Lob)
    }

    /// The depths (m from the net) it is aimed at.
    fn depths(self) -> &'static [f32] {
        match self {
            Shot::Topspin | Shot::Slice | Shot::Smash => &[BASELINE - 1.5, SERVICE_LINE + 0.5, SERVICE_LINE - 2.0],
            Shot::Lob => &[BASELINE - 1.5, BASELINE - 3.0],
            Shot::Drop => &[2.0, 3.5],
        }
    }
}

/// How far ahead the head looks (the tactics depth dial).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TacticsDepth {
    /// Just this ball: put it where the opponent isn't.
    OpenCourt,
    /// This ball and the next: also drag the opponent out of position for the ball after.
    #[default]
    NextBall,
}

/// The score as the bot's player sees it: this game's points (0, 15, 30, 40 as 0..=3; past that, deuce and
/// advantage as the counts go on) and the set's games, its own first, and whether it serves this game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub points: [u8; 2],
    pub games: [u8; 2],
    pub serving: bool,
}

impl Score {
    /// How big the point is, 0 (nothing on it) to 1 (a break point against, late in the set): the head plays
    /// safer the bigger it is.
    pub fn pressure(&self) -> f32 {
        let [me, them] = self.points.map(i32::from);
        let game_point = |a: i32, b: i32| a >= 3 && a > b;
        let mut p: f32 = 0.0;
        if game_point(them, me) {
            // the opponent can win the game: worst when it is the bot's own serve
            p = if self.serving { 1.0 } else { 0.6 };
        } else if game_point(me, them) {
            p = 0.4;
        } else if me >= 3 && me == them {
            p = 0.3;
        }
        let late = self.games[0].max(self.games[1]) >= 5;
        (p * if late { 1.0 } else { 0.8 }).min(1.0)
    }

    /// How much the head weighs the risk of missing, against its usual: more on a big point (`pressure`), less
    /// with a lead in games to play with (a break up or more swings freer), more when behind.
    pub fn caution(&self) -> f32 {
        let lead = (f32::from(self.games[0]) - f32::from(self.games[1])).clamp(-2.0, 2.0);
        (1.0 + self.pressure()) * (1.0 - 0.15 * lead)
    }
}

/// What the bot has learnt of the opponent's habits this match, seen from the bot's end (`frame`): where the
/// opponent ends up after each kind of shot the bot plays, and which lane they hit to from each lane. Empty means
/// the head assumes nothing beyond where they stand. Filled by the memory as the match goes on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Habits {
    /// After the bot plays each `Shot` (by its order in `Shot::ALL`): where the opponent usually is when the ball
    /// reaches them (x, z, the bot's frame).
    after: [Option<[f32; 2]>; 5],
    /// From each lane the opponent hits from (left, middle, right as the bot looks at them): how often their ball
    /// went to each of the bot's lanes (left, middle, right as the bot looks).
    replies: [[u32; 3]; 3],
}

impl Habits {
    /// Says the opponent usually is at `at` (x, z, the bot's frame) when the bot's `shot` reaches them.
    pub fn set_after(&mut self, shot: Shot, at: [f32; 2]) {
        self.after[shot.index()] = Some(at);
    }

    pub fn after(&self, shot: Shot) -> Option<[f32; 2]> {
        self.after[shot.index()]
    }

    /// Counts a reply: the opponent hit from lane `from` to the bot's lane `to` (0 left, 1 middle, 2 right, as the
    /// bot looks).
    pub fn add_reply(&mut self, from: usize, to: usize) {
        self.replies[from.min(2)][to.min(2)] += 1;
    }

    /// The lane the opponent usually replies to from lane `from`, and how sure that is (its share of the replies,
    /// 0 with none seen).
    pub fn reply(&self, from: usize) -> (usize, f32) {
        let row = self.replies[from.min(2)];
        let total: u32 = row.iter().sum();
        let (lane, &n) = row.iter().enumerate().max_by_key(|&(i, &n)| (n, std::cmp::Reverse(i))).unwrap();
        (lane, if total == 0 { 0.0 } else { n as f32 / total as f32 })
    }
}

/// What the head thinks about: the court as the bot sees it.
#[derive(Clone, Copy, Debug)]
pub struct Situation<'a> {
    /// The bot's player and the opponent (game x, y, z; the net at z = 0).
    pub me: V3,
    pub them: V3,
    /// What the bot's eyes read of the ball, and how far behind they are (ticks).
    pub sight: &'a Sight,
    pub delay: u32,
    pub score: Score,
    pub habits: &'a Habits,
}

/// Where and how the bot reads it will meet the ball.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    /// Game x, z.
    pub at: [f32; 2],
    /// How high above the ground (m).
    pub height: f32,
    /// Taken out of the air (no bounce on the bot's side first).
    pub volley: bool,
    /// Ticks from now.
    pub ticks: f32,
}

/// The head's pick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choice {
    pub shot: Shot,
    /// Where the bot means the ball to bounce (game x, z).
    pub target: [f32; 2],
    /// The stick the bot holds as it plays it (court x, z; length up to 1), for the hands.
    pub aim: [f32; 2],
    /// How good the head thought it (higher is better; only comparable within one pick).
    pub value: f32,
}

impl Choice {
    /// The plan the hands carry out: stand where the ball is read to come, press the shot's button, aim.
    pub fn plan(&self) -> Plan {
        Plan { to: Spot::Read, shot: self.shot.button(), aim: Some(self.aim) }
    }
}

/// The bot's head. One per bot per match.
#[derive(Clone, Debug, Default)]
pub struct Head {
    pub depth: TacticsDepth,
}

impl Head {
    /// How fast the bot expects the opponent to run (m/tick, about 6 m/s).
    pub const RUN: f32 = 0.1;
    /// Running back toward their own baseline goes at this share of `RUN`.
    pub const BACK: f32 = 0.6;
    /// How far (m) the opponent reaches from where they stand.
    pub const REACH: f32 = 1.2;
    /// A ball met this high (m) or higher, out of the air, can be smashed.
    pub const SMASH_HEIGHT: f32 = 2.0;
    /// Within this far (m) of the net a smash is easy; behind it, the deeper the riskier.
    pub const SMASH_NEAR: f32 = SERVICE_LINE;
    /// The height (m) the bot expects to meet a bounced ball at.
    pub const BOUNCED_HEIGHT: f32 = 0.9;
    /// A volley met lower than this (m) can't be driven.
    pub const LOW: f32 = 0.6;
    /// The opponent counts as at the net within this far (m) of it.
    pub const AT_NET: f32 = SERVICE_LINE;
    /// Targets across the court as shares of the singles sideline (0 is the middle).
    pub const ACROSS: [f32; 5] = [-0.8, -0.4, 0.0, 0.4, 0.8];
    /// Weights: open court (how late the opponent is, saturating over about `LATE` ticks), line risk, the next ball.
    const W_OPEN: f32 = 1.0;
    const LATE: f32 = 40.0;
    const W_RISK: f32 = 1.2;
    const W_NEXT: f32 = 0.35;

    pub fn new(depth: TacticsDepth) -> Head {
        Head { depth }
    }

    /// The best shot and target for the ball the bot reads coming; `None` when no ball is coming its way.
    pub fn choose(&self, s: &Situation) -> Option<Choice> {
        self.weigh(s).into_iter().reduce(|best, c| if c.value > best.value { c } else { best })
    }

    /// Every shot and target the head considers for the ball it reads coming, each with its value, in the order
    /// tried (empty when no ball is coming its way).
    pub fn weigh(&self, s: &Situation) -> Vec<Choice> {
        let Some(c) = contact(s.me, s.sight, s.delay) else {
            return Vec::new();
        };
        let f = facing(s.me);
        let mut all = Vec::new();
        for shot in Shot::ALL.into_iter().filter(|&shot| can_play(shot, &c)) {
            for &depth in shot.depths() {
                for &across in &Self::ACROSS {
                    let target = [across * SINGLES_SIDELINE * f, depth * f];
                    let value = self.value(s, &c, shot, target);
                    all.push(Choice { shot, target, aim: aim(target, f), value });
                }
            }
        }
        all
    }

    /// How good `shot` to `target` looks from contact `c`.
    fn value(&self, s: &Situation, c: &Contact, shot: Shot, target: [f32; 2]) -> f32 {
        let f = facing(s.me);
        let them = expected(s, shot);
        let late = (late_by(c.at, them, shot, target) / Self::LATE).tanh();
        let risk = risk(s, c, shot, target, f);
        let mut v = Self::W_OPEN * late - Self::W_RISK * s.score.caution() * risk;
        v += fit(s, c, shot, target, f);
        if self.depth == TacticsDepth::NextBall {
            v += Self::W_NEXT * next_ball(s, target, f);
        }
        v
    }
}

/// Whether `shot` can be played off contact `c` at all.
fn can_play(shot: Shot, c: &Contact) -> bool {
    match shot {
        Shot::Smash => c.volley && c.height >= Head::SMASH_HEIGHT,
        // a drive or a drop needs the ball below the shoulder; a low volley can't be driven
        Shot::Topspin => c.height < Head::SMASH_HEIGHT && !(c.volley && c.height < Head::LOW),
        Shot::Drop => c.height < Head::SMASH_HEIGHT,
        Shot::Slice | Shot::Lob => true,
    }
}

/// The way the bot faces along z: +1 from the −z end, −1 from the +z end.
fn facing(me: V3) -> f32 {
    if me[2] > 0.0 { -1.0 } else { 1.0 }
}

/// A court point (x, z) turned so the bot looks toward +z: how `Habits` keeps its spots.
pub fn frame(me: V3, p: [f32; 2]) -> [f32; 2] {
    let f = facing(me);
    [p[0] * f, p[1] * f]
}

/// The opponent's lane (0 left, 1 middle, 2 right) of an x as the bot looks (the bot's frame).
pub fn lane(x_framed: f32) -> usize {
    let third = SINGLES_SIDELINE / 3.0;
    if x_framed < -third {
        0
    } else if x_framed > third {
        2
    } else {
        1
    }
}

/// Where and how the bot reads it will meet the ball (`Hands::AHEAD` in front of it): flown on from its read with
/// gravity; a bounce read on its side before then makes it a ground stroke at `Head::BOUNCED_HEIGHT`. `None` when
/// the ball isn't coming or is past.
pub fn contact(me: V3, s: &Sight, delay: u32) -> Option<Contact> {
    const GRAVITY: f32 = 0.002_450;
    let vz = s.ball_vel[2];
    if vz * me[2] <= 0.0 {
        return None;
    }
    let line = me[2] - me[2].signum() * Hands::AHEAD;
    if (line - s.ball[2]) / vz <= 0.0 {
        return None;
    }
    let bounced_first = s.bounce.filter(|b| b.at[1] * me[2] > 0.0 && (line - b.at[1]) / vz > 0.0);
    if let Some(b) = bounced_first {
        // the eyes count the bounce's ticks from the bot's now already; the out-of-the-air path below counts from
        // the seen ball, `delay` ticks back
        let ticks = b.ticks as f32 + (line - b.at[1]).abs() / vz.abs();
        let x = b.at[0] + s.ball_vel[0] / vz * (line - b.at[1]);
        return Some(Contact { at: [x, line], height: Head::BOUNCED_HEIGHT, volley: false, ticks });
    }
    // out of the air: the ballistic height where it crosses the line (+y is down)
    let t = (line - s.ball[2]) / vz;
    let y = s.ball[1] + s.ball_vel[1] * t + 0.5 * GRAVITY * t * t;
    Some(Contact {
        at: [s.ball[0] + s.ball_vel[0] * t, line],
        height: (-y).max(0.0),
        volley: true,
        ticks: t - delay as f32,
    })
}

/// Where the bot expects the opponent to be as the ball comes: where they stand, or, once it has learnt their
/// habit after this kind of shot, there.
fn expected(s: &Situation, shot: Shot) -> [f32; 2] {
    match s.habits.after(shot) {
        Some(p) => frame(s.me, p),
        None => [s.them[0], s.them[2]],
    }
}

/// How many ticks too late the opponent at `them` is to get a racket on `shot` from `from` to `target`, at the
/// best point of the ball's path for them (negative: they get there with time to spare). A ball that isn't high
/// can be cut off anywhere from the net on; a high one only around its bounce and after.
fn late_by(from: [f32; 2], them: [f32; 2], shot: Shot, target: [f32; 2]) -> f32 {
    let d = [target[0] - from[0], target[1] - from[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
    let u = [d[0] / len, d[1] / len];
    // the path on: to the net, the bounce, and 3 m past it
    let start = if shot.high() { len - 2.0 } else { (-from[1] / u[1]).clamp(0.0, len) };
    let end = len + 3.0;
    let mut least = f32::MAX;
    let mut at = start;
    while at <= end {
        let p = [from[0] + u[0] * at, from[1] + u[1] * at];
        // running back toward their own baseline (turning, backpedalling) is slower than running forward or across
        let along = p[1].abs() - them[1].abs();
        let along = if along > 0.0 { along / Head::BACK } else { along };
        let run = (((p[0] - them[0]).powi(2) + along * along).sqrt() - Head::REACH).max(0.0);
        // past the bounce the ball has slowed
        let ball = if at <= len { at / shot.pace() } else { len / shot.pace() + (at - len) / (0.6 * shot.pace()) };
        least = least.min(run / Head::RUN - ball);
        at += 0.5;
    }
    least
}

/// The chance-like risk (0..1) of `shot` to `target` missing: by how near it is to the lines for its spread,
/// widened by a hard ball (fast, low or high out of the air) and by a long way to the target.
fn risk(s: &Situation, c: &Contact, shot: Shot, target: [f32; 2], f: f32) -> f32 {
    let depth = target[1] * f;
    let margin = (SINGLES_SIDELINE - target[0].abs()).min(BASELINE - depth).min(depth);
    let pace = (s.sight.ball_vel[0].powi(2) + s.sight.ball_vel[2].powi(2)).sqrt();
    let mut spread = shot.spread() * (1.0 + pace / 0.6);
    if c.volley && c.height < Head::LOW {
        spread *= 1.5;
    }
    let dist = ((target[0] - c.at[0]).powi(2) + (target[1] - c.at[1]).powi(2)).sqrt();
    spread *= 0.7 + 0.3 * dist / (2.0 * BASELINE);
    (-margin.max(0.0) / spread).exp()
}

/// How well `shot` suits the ball and the opponent's place (beyond the open court).
fn fit(s: &Situation, c: &Contact, shot: Shot, target: [f32; 2], f: f32) -> f32 {
    // where the bot expects them as the ball arrives (their habit, else where they stand)
    let them_depth = expected(s, shot)[1] * f;
    let my_depth = -c.at[1] * f;
    match shot {
        // the deeper the bot stands, the more an overhead can go wrong
        Shot::Smash => 0.5 - 0.15 * (my_depth - Head::SMASH_NEAR).max(0.0),
        // a lob is for a player at the net; elsewhere it gives them time
        Shot::Lob if them_depth < Head::AT_NET => 0.3,
        Shot::Lob => -0.6,
        // a drop is for an opponent far back, played from well inside the court
        Shot::Drop => {
            let far_back = (them_depth - (BASELINE - 1.0)).clamp(-1.0, 1.0);
            0.4 * far_back - 0.12 * (my_depth - SERVICE_LINE).max(0.0)
        }
        // a drive wants a ball near the waist; a slice is the safe one and a little slower
        // a drive or slice wants depth
        Shot::Topspin => -0.3 * (c.height - Head::BOUNCED_HEIGHT).abs() + short(target, f),
        Shot::Slice => -0.05 + short(target, f),
    }
}

/// What depth is worth to a drive: a deep one pins the opponent back, one landing short sits up for them, and one
/// inside the service line is a short angle, hard to keep in on purpose.
fn short(target: [f32; 2], f: f32) -> f32 {
    let depth = target[1] * f;
    if depth < SERVICE_LINE { -0.6 } else { 0.4 * (depth - SERVICE_LINE) / (BASELINE - SERVICE_LINE) }
}

/// The next ball: dragging the opponent wide or deep opens the court for the bot's next shot; a target whose
/// usual reply (by `Habits`) comes back to a lane the bot isn't in costs some.
fn next_ball(s: &Situation, target: [f32; 2], f: f32) -> f32 {
    let wide = target[0].abs() / SINGLES_SIDELINE;
    let deep = (target[1] * f / BASELINE).clamp(0.0, 1.0);
    let mut v = 0.7 * wide + 0.3 * deep;
    let from = lane(target[0] * f);
    let (to, sure) = s.habits.reply(from);
    if sure > 0.0 {
        // the bot's lane as it looks (its frame): a reply away from it means a run
        let mine = lane(s.me[0] * f);
        v -= sure * (to as f32 - mine as f32).abs() * 0.5;
    }
    v
}

/// The stick for a target (court x, z): across by its share of the sideline, along by how deep, from the middle
/// of the opponent's half (toward their baseline is up the court for the bot at `f`).
fn aim(target: [f32; 2], f: f32) -> [f32; 2] {
    let mid = BASELINE / 2.0;
    let x = target[0] / SINGLES_SIDELINE;
    let z = (target[1] * f - mid) / mid * f;
    let len = (x * x + z * z).sqrt();
    if len > 1.0 { [x / len, z / len] } else { [x, z] }
}
