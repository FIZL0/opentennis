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

use super::doubles::{Doubles, Role, ServeWatch};
use super::partner::{self, Call, Share};
use super::eyes::{Eyes, Sight};
use super::hands::{self, Hands, Plan, Spot};
use super::head::{Head, Situation, TacticsDepth};
use super::lob::{self, Retreat};
use super::switch::Switch;
use super::memory::Memory;
use super::style::{self, Phase, Style};
use super::{Around, Bot, Moment, View, VirtualPad, pad};
use crate::lines::{SERVICE_LINE, SINGLES_SIDELINE};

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
    /// F112: where it stands between shots (`style`), the part of the point it is in, its home spot this tick, whether
    /// its serve this point is hit, and whether the ball came toward it the tick before (to see its own hits).
    pub style: Style,
    phase: Phase,
    home: Option<[f32; 2]>,
    served: bool,
    toward: bool,
    /// F112: in doubles, the serve until it is returned (a partner leaves it alone).
    serve_watch: ServeWatch,
    /// F112a: in doubles, its half of the court and its call on the coming ball.
    share: Share,
    /// F117: its watch for a ball over its head.
    retreat: Retreat,
    /// F112b: in doubles, the half it covers now (switching with its partner) and its cover for a partner pulled wide.
    switch: Switch,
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
            style: Style::AllCourt,
            phase: Phase::Rally,
            home: None,
            served: false,
            toward: false,
            serve_watch: ServeWatch::default(),
            share: Share::default(),
            retreat: Retreat::default(),
            switch: Switch::default(),
        }
    }

    /// The same bot playing `style`.
    pub fn with_style(self, style: Style) -> HumanBot {
        HumanBot { style, ..self }
    }

    pub fn at(level: Level, seed: u64) -> HumanBot {
        HumanBot::new(level.dials(), seed)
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

impl HumanBot {
    /// A coming ball it sees is read once its eyes place the bounce, it saw the bounce, or the ball is this many ticks
    /// from it (a volley).
    pub const READ_CLOSE: f32 = 24.0;
    /// A ball moving toward it slower than this (m/tick) isn't coming yet (a toss, a ball dropped).
    pub const COMING: f32 = 0.05;
    /// Coming in, it closes on the net while the read ball is more than this many ticks from its racket.
    pub const CLOSE_IN: f32 = 12.0;
    /// It splits within this far (m) of its home spot, while the ball is this far (m, along the court) from the
    /// opponent on its way to them.
    pub const SPLIT_NEAR: f32 = 1.2;
    pub const SPLIT_BALL: f32 = 2.5;
    /// The ball moving away from it within this far (m) of it: it just hit it.
    pub const OWN_HIT: f32 = 3.0;

    /// The part of the point it is in: at the start of a point serving or returning, then after each of its own hits
    /// what its style says (`Style::after_shot`), from where it met the ball.
    fn follow_point(&mut self, v: &View) {
        let toward = v.ball_vel[2] * v.me[2] > 0.0;
        match v.moment {
            Moment::Serve | Moment::Between => {
                self.phase = if v.serving { Phase::Rally } else { Phase::Returning };
                self.served = false;
            }
            Moment::Rally => {
                let away = v.ball_vel[2] * v.me[2] < 0.0;
                let near = ((v.ball[0] - v.me[0]).powi(2) + (v.ball[2] - v.me[2]).powi(2)).sqrt() < Self::OWN_HIT;
                let serve = v.serving && !self.served;
                if away && near && (self.toward || serve) {
                    self.phase = self.style.after_shot(self.phase, v.me[2].abs(), serve);
                    self.served = true;
                }
            }
        }
        self.toward = toward;
    }

    /// F112: in doubles, where a partner stands while the point starts: its formation spot from before the serve
    /// until the serve is returned (`None` once it is, and always for the server and the receiver). It also sets the
    /// part of the point each role starts in: the receiver returning, the partners at the net.
    fn holds_formation(&mut self, v: &View, d: &Doubles) -> Option<[f32; 2]> {
        if v.moment == Moment::Serve {
            self.serve_watch.ready(d.server[2]);
            self.phase = match d.role {
                Role::Server => Phase::Rally,
                Role::Receiver => Phase::Returning,
                Role::ServerPartner | Role::ReceiverPartner => Phase::AtNet,
            };
        }
        let unreturned = self.serve_watch.watch(v.ball, v.ball_vel);
        (d.role.partner() && unreturned).then(|| d.role.formation([d.server[0], d.server[2]]))
    }

    /// Whether its eyes have a read of the ball `s` coming to it: the bounce placed, the bounce seen, or the ball close.
    fn has_read(&self, v: &View, s: &Sight) -> bool {
        // coming at it, faster than a toss drifts
        if s.ball_vel[2] * v.me[2] < Self::COMING {
            return false;
        }
        let ticks = (v.me[2] - s.ball[2]) / s.ball_vel[2];
        let on_my_half = s.bounce.is_some_and(|b| b.at[1] * v.me[2] > 0.0);
        on_my_half || self.bounced || ticks < Self::READ_CLOSE
    }

    /// At the net (or following its serve in), near its home spot, the ball nearly at the opponent's racket: it
    /// splits, standing still to push off either way.
    /// At the net, or following its serve in.
    fn forward(&self) -> bool {
        self.phase == Phase::AtNet || self.phase == Phase::Serving && self.style == Style::NetRusher
    }

    fn splits(&self, v: &View, around: &Around, home: [f32; 2]) -> bool {
        let forward = self.forward();
        let going = v.ball_vel[2] * v.me[2] < 0.0;
        let near = ((v.me[0] - home[0]).powi(2) + (v.me[2] - home[1]).powi(2)).sqrt() < Self::SPLIT_NEAR;
        forward && going && near && (v.ball[2] - around.them[2]).abs() < Self::SPLIT_BALL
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
        self.tick_around(v, &Around { them, ..Default::default() }, pad);
    }

    fn tick_around(&mut self, v: &View, around: &Around, pad: &mut VirtualPad) {
        // the eyes and the memory watch every tick, so they have the ball's history when it matters
        let sight = self.eyes.look(v);
        if let Some(m) = self.memory.as_mut() {
            m.watch(v, around.them);
        }
        let lean = self.memory.as_ref().and_then(|m| m.lean(v, around.them, sight.as_ref())).map(|l| l.at);
        self.follow_point(v);
        if v.moment == Moment::Serve {
            self.share.start();
            if let Some(d) = around.doubles {
                self.switch.start(v.me, d.partner);
            }
        }
        match v.moment {
            Moment::Serve if v.serving => {
                self.home = None;
                return self.serve(v, pad);
            }
            Moment::Between => {
                self.serve.tossed = None;
                self.home = None;
                pad.centre();
                return;
            }
            _ => self.serve.tossed = None,
        }
        if let Some(d) = around.doubles
            && let Some(spot) = self.holds_formation(v, &d)
        {
            // a partner at the start of a point: its formation spot, and no eye on the serve or its return
            self.home = Some(spot);
            let plan = Plan { to: Spot::At(spot), ..Plan::default() };
            return self.hands.tick(v, None, self.eyes.delay, &plan, pad);
        }
        // its home spot: its style's place for this part of the point, halving the opponent's angles; the memory
        // only nudges it sideways
        let mut home = style::nudged(style::home(self.style, self.phase, v.me[2], [around.them[0], around.them[2]]), lean.map(|l| l[0]));
        if let Some(d) = around.doubles.filter(|_| self.phase != Phase::Returning) {
            // F112a: in a doubles rally, the middle of its own half at its doubles depth
            let end = if v.me[2] < 0.0 { -1.0 } else { 1.0 };
            home = self.switch.cover(v.me, d.partner, end, partner::depth(self.style, self.phase), around.them[0]);
        }
        self.home = Some(home);
        let habits = Default::default();
        // the bounce on its half, as it sees it: falling one tick (+y is down), rising the next
        if let Some(s) = sight.as_ref() {
            if s.ball_vel[2] * v.me[2] <= 0.0 {
                self.bounced = false;
            } else {
                self.bounced |= s.ball[2] * v.me[2] > 0.0 && self.fall > 0.0 && s.ball_vel[1] < 0.0;
            }
            self.fall = s.ball_vel[1];
        }
        // it leaves its home spot for the ball only once its eyes have a read of it
        let read = sight.as_ref().filter(|s| self.has_read(v, s));
        // F112a: in doubles, its call on the ball: it swings only at a ball it called, and leaves one its partner
        // takes alone, eyes and hands both
        let call = around.doubles.and_then(|d| {
            let draw = self.spread();
            let call = self.share.tick(v.me, d.partner, sight.as_ref(), read.is_some(), self.eyes.delay, draw);
            // F112b: a ball one of them takes over on the other's half switches their halves
            let coming = sight.as_ref().is_some_and(|s| s.ball_vel[2] * v.me[2] > 0.0);
            let takes = call == Some(Call::Mine) && !self.share.hopeless();
            self.switch.tick(v.me, d.partner, call, self.share.reads(), takes, coming);
            call
        });
        if around.doubles.is_some() && (call != Some(Call::Mine) || self.share.hopeless()) {
            // the hands see the ball only going away, so a ball they swung at is done with and the next is a new swing
            let going = sight.as_ref().filter(|s| s.ball_vel[2] * v.me[2] <= 0.0);
            let plan = Plan { to: Spot::At(home), ..Plan::default() };
            return self.hands.tick(v, going, self.eyes.delay, &plan, pad);
        }
        // F117: a ball over its head: it turns and runs back to meet it (in doubles, only a ball it called)
        if let Some(m) = self.retreat.look(v.me, sight.as_ref(), self.eyes.delay, self.bounced) {
            return self.run_back(v, around, sight.as_ref(), &m, pad);
        }
        let situation = read.map(|s| Situation {
            me: v.me,
            them: around.them,
            sight: s,
            delay: self.eyes.delay,
            score: around.score,
            habits: self.memory.as_ref().map_or(&habits, |m| m.habits()),
        });
        let plan = match situation.as_ref().and_then(|s| self.head.choose(s)) {
            Some(choice) => {
                if let Some(m) = self.memory.as_mut() {
                    m.played(choice.shot);
                }
                let mut plan = choice.plan();
                // a short ball: it runs in to meet it on the way down, rather than wait where it stands
                let back = v.me[2].signum();
                let short = read.and_then(|s| best_meet(v.me, s, self.bounced)).filter(|(at, _)| (v.me[2] - at[1]) * back > Hands::AHEAD + Self::SHORT);
                if let Some((at, _)) = short {
                    plan.to = Spot::At([at[0], at[1] + back * Hands::AHEAD]);
                } else if let Some(m) = read.filter(|_| self.forward()).and_then(|s| hands::meet(v.me, s, self.eyes.delay, self.bounced)).filter(|m| m.ticks > Self::CLOSE_IN) {
                    // coming in: it keeps closing on the net as it moves across to the ball
                    plan.to = Spot::At([m.x, home[1]]);
                }
                plan
            }
            // no read: home, and a split (standing still) as the opponent hits once it is there
            None if self.splits(v, around, home) => Plan { to: Spot::Still, ..Plan::default() },
            None => Plan { to: Spot::At(home), ..Plan::default() },
        };
        self.hands.tick(v, sight.as_ref(), self.eyes.delay, &plan, pad);
    }

    fn stance(&self) -> Option<([f32; 2], Phase)> {
        self.home.map(|h| (h, self.phase))
    }
}

impl HumanBot {
    /// F117: chasing a ball that goes over its head: it runs to where it means to meet it (`m`) and picks its shot as
    /// if it stood there already, an overhead out of the air or a stroke after the bounce; the press is timed for that
    /// spot.
    fn run_back(&mut self, v: &View, around: &Around, sight: Option<&Sight>, m: &lob::Meet, pad: &mut VirtualPad) {
        let from = [m.stand[0], v.me[1], m.stand[1]];
        let habits = Default::default();
        let choice = sight.and_then(|s| {
            self.head.choose(&Situation {
                me: from,
                them: around.them,
                sight: s,
                delay: self.eyes.delay,
                score: around.score,
                habits: self.memory.as_ref().map_or(&habits, |m| m.habits()),
            })
        });
        let mut plan = match choice {
            Some(c) => {
                if let Some(mem) = self.memory.as_mut() {
                    mem.played(c.shot);
                }
                c.plan()
            }
            // nothing it can read from there yet: a lob back buys time
            None => Plan { shot: pad::TRIANGLE, ..Plan::default() },
        };
        plan.to = Spot::At(m.stand);
        self.hands.tick_from(v, sight, self.eyes.delay, &plan, from, pad);
    }
}
