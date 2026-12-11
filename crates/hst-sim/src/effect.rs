//! Effect models (`AZUMA/C_EFF/EFFCT.XB0`): a model played by key channels, each on its own clock — node
//! animation (`.ANI`, a hierarchy under a scene root), morph-target weights (`.MOR`) and material alpha (`.MTA`,
//! tracks named after the materials they drive). Starting an effect sets every clock to 0 and plays its first frame; each
//! frame advances them as a motion clock ([`Clock`], speed 1, clamped), the model's nodes first, then the
//! morphs, then the alphas. The effect ends the frame the morph clock's sampled time reaches the morph length (the
//! last key of its bound tracks, in frames): the frames before that are drawn.
//!
//! `.UVA` files sit beside some effects but never play: the game loads them into the alpha channel as a second
//! clip it never selects.

#![deny(clippy::float_arithmetic)]

use hst_data::{ani::Anim, mdl::Model, mor::Tracks, mtl::Material};

use crate::{
    face,
    motion::Clock,
    pose::{Clip, M4, Skeleton},
    ps2::{F, f32s, fs},
    shot::kind,
    world,
};

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct Track {
    /// Morph target or material index.
    target: usize,
    /// The keys never change once loaded: shared, as `Effect`'s skeleton and clip (B958).
    ticks: std::sync::Arc<[i32]>,
    values: std::sync::Arc<[[f32; 4]]>,
    cursor: usize,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct Channel {
    tracks: Vec<Track>,
    ticks_per_frame: f32,
    pub(crate) length: f32,
    pub(crate) clock: Clock,
}

impl Channel {
    /// Tracks whose name `bind` finds, in file order.
    pub(crate) fn new(t: &Tracks, bind: impl Fn(&str) -> Option<usize>) -> Channel {
        let tracks: Vec<Track> = t
            .tracks
            .iter()
            .filter_map(|tr| Some(Track { target: bind(&tr.name)?, ticks: tr.ticks[..].into(), values: tr.values[..].into(), cursor: 0 }))
            .collect();
        let length = face::length(tracks.iter().map(|t| &t.ticks[..]), t.ticks_per_frame);
        Channel { tracks, ticks_per_frame: t.ticks_per_frame as f32, length, clock: Clock::start(1.0, false, None) }
    }

    /// The channel played at `build`'s rate: its keys keep their ticks, so at 50 Hz it takes fewer frames.
    fn retime(&mut self, build: crate::build::Build) {
        let rate = build.motion_rate(self.ticks_per_frame as i32, None);
        let last = self.tracks.iter().filter_map(|t| t.ticks.last().copied()).fold(0, i32::max);
        self.ticks_per_frame = rate as f32;
        self.length = build.clip_length(last as f32, self.ticks_per_frame);
    }

    /// Sample every track at the clock's sampled time into `out[target]` (`empty` for a track without keys).
    pub(crate) fn apply(&mut self, out: &mut [f32], empty: f32) {
        let t = (F(self.clock.sampled) * self.ticks_per_frame).0;
        for tr in &mut self.tracks {
            out[tr.target] = if tr.ticks.is_empty() { empty } else { face::sample(&tr.ticks, &tr.values, t, &mut tr.cursor, false)[0] };
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Effect {
    /// The model's bones and animation never change once loaded: shared, so copying an effect (a rollback's state
    /// save, every tick online) doesn't copy them (B958).
    pub skeleton: std::sync::Arc<Skeleton>,
    pub clip: std::sync::Arc<Clip>,
    model: Clock,
    morph: Channel,
    alpha: Channel,
    /// Per morph target of the model its weight.
    pub weights: Vec<f32>,
    /// Per material its alpha (1 = the MTL's 0x80): the `.MTA` value for driven materials, else the MTL's own.
    pub alphas: Vec<f32>,
    /// Started and not yet ended: drawn this frame.
    pub live: bool,
    /// The morph and alpha clocks wrap and the effect never ends (the landing marker's pulse).
    pub looping: bool,
    /// Past the end the clocks stay on the last frame and the effect stays live (the smash marker, drawn until the
    /// ball bounces).
    pub hold: bool,
}

impl Effect {
    pub fn new(mdl: &Model, ani: &Anim, mor: &Tracks, mta: &Tracks, materials: &[Material]) -> Effect {
        let skeleton = Skeleton { names: mdl.node_names.clone(), parent: mdl.node_parent.clone(), rest: mdl.node_local.clone() };
        let clip = Clip::new(&skeleton, ani);
        let morph = Channel::new(mor, |n| mdl.morph_names.iter().position(|m| m == n));
        let alpha = Channel::new(mta, |n| materials.iter().position(|m| m.name == n));
        Effect {
            skeleton: skeleton.into(),
            clip: clip.into(),
            model: Clock::start(1.0, false, None),
            morph,
            alpha,
            weights: vec![0.0; mdl.morph_names.len()],
            alphas: materials.iter().map(|m| m.color[3]).collect(),
            live: false,
            looping: false,
            hold: false,
        }
    }

    /// The effect as `build` plays it. The European program plays an effect's animation, morph and alpha keys at
    /// 60/50 as many ticks a frame (80 → 96, as a motion: `Build::motion_rate`), so it keeps its real-time speed and
    /// ends in fewer frames; its clocks still count whole frames. Nothing changes at 60 Hz.
    pub fn for_build(mut self, build: crate::build::Build) -> Effect {
        if !build.fifty() {
            return self;
        }
        self.morph.retime(build);
        self.alpha.retime(build);
        let clip = &*self.clip;
        let rate = build.motion_rate(clip.ticks_per_frame as i32, None) as f32;
        if rate != clip.ticks_per_frame {
            // the clip's last key tick, a whole number: its length is that over its ticks per frame
            let last = (F(clip.length) * clip.ticks_per_frame).0.round();
            self.clip = Clip { ticks_per_frame: rate, length: build.clip_length(last, rate), tracks: clip.tracks.clone() }.into();
        }
        self.set_zero();
        self
    }

    /// Start (or restart) the effect: its first frame, sampled at time 0.
    pub fn start(&mut self) {
        self.live = true;
        self.set_zero();
        self.tick();
    }

    fn set_zero(&mut self) {
        self.model = Clock::start(1.0, false, None);
        for c in [&mut self.morph.clock, &mut self.alpha.clock] {
            *c = Clock::start(1.0, self.looping, None);
        }
        self.morph.apply(&mut self.weights, 0.0);
        self.alpha.apply(&mut self.alphas, 1.0);
    }

    /// One frame: advance every channel; once both the morph and the alpha track are past their ends the effect resets
    /// to 0 and ends (unless held): a fade longer than the morph keeps it drawn (the spray's, B1126).
    pub fn tick(&mut self) {
        if !self.live {
            return;
        }
        self.model.tick(self.clip.length);
        self.morph.clock.tick(self.morph.length);
        self.morph.apply(&mut self.weights, 0.0);
        self.alpha.clock.tick(self.alpha.length);
        self.alpha.apply(&mut self.alphas, 1.0);
        if !self.looping && !self.hold && self.morph.clock.done(self.morph.length) && self.alpha.clock.done(self.alpha.length) {
            self.live = false;
            self.set_zero();
        }
    }

    /// The model clock's sampled time and the morph/alpha clocks' (frames).
    pub fn times(&self) -> [f32; 3] {
        [self.model.sampled, self.morph.clock.sampled, self.alpha.clock.sampled]
    }

    /// Every node's local matrix this frame.
    pub fn locals(&self) -> Vec<M4> {
        self.clip.locals(&self.skeleton, self.model.sampled)
    }
}

/// One entry of the landing marker's predicted ball path (y up, as the game stores it): position, velocity and
/// bounces so far.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct PathEntry {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub bounces: i32,
}

/// The smash-point marker's search: for each human on the receiving team (up to two), the point where the
/// predicted ball, having risen to that player's smash top, comes back down below the middle of the smash window
/// moving away from the net at least 1.5 m from it. Searched a frame's worth of new path entries at a time; two
/// players' points are drawn at their midpoint. Each candidate may name the player it is searched for: the
/// gallery's "This is it!" line (`sound::Gallery`) reads which player each point was placed for.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SmashSearch {
    /// Per candidate: smash top, middle height, state ([`search`]) and the player it is searched for.
    cands: Vec<(f32, f32, i32, Option<usize>)>,
    pending: usize,
    next: usize,
    /// The points placed (x, z), in order.
    pub marks: Vec<[f32; 2]>,
    /// The player each of `marks` was searched for (`None`: a candidate that names none).
    pub whose: Vec<Option<usize>>,
}

/// A smash-point candidate's state.
pub mod search {
    /// The ball hasn't reached the smash top yet.
    pub const RISING: i32 = 0;
    pub const FALLING: i32 = 1;
    pub const PLACED: i32 = 2;
    pub const GAVE_UP: i32 = -1;
}

/// A smash point is only placed this far (m) from the net or more.
const SMASH_NET_GAP: f32 = 1.5;

impl SmashSearch {
    /// Candidates' smash `[top, middle]` heights, for no player in particular.
    pub fn new(heights: &[[f32; 2]]) -> SmashSearch {
        Self::of(&heights.iter().map(|&h| (h, None)).collect::<Vec<_>>())
    }

    /// Candidates' smash `[top, middle]` heights, each with the player it is searched for (if any).
    pub fn of(cands: &[([f32; 2], Option<usize>)]) -> SmashSearch {
        let cands: Vec<_> = cands.iter().map(|&([t, m], who)| (t, m, search::RISING, who)).collect();
        SmashSearch { pending: cands.len(), cands, next: 0, marks: vec![], whose: vec![] }
    }

    /// Search `path` from where the last call stopped; true when this call placed the first point (the marker's
    /// animation starts).
    pub fn search(&mut self, path: &[PathEntry]) -> bool {
        let before = self.marks.len();
        let mut i = self.next;
        while self.pending > 0 && i < path.len() {
            let e = path[i];
            for c in &mut self.cands {
                use search::*;
                match c.2 {
                    RISING if c.0 <= e.pos[1] => c.2 = FALLING,
                    RISING if e.bounces > 0 => {
                        c.2 = GAVE_UP;
                        self.pending -= 1;
                    }
                    FALLING if e.vel[1] <= 0.0 && e.pos[1] < c.1 => {
                        let p = path[i - 1].pos;
                        let sign = |v: f32| if v < 0.0 { -1 } else { 1 };
                        if sign(e.vel[2]) == sign(p[2]) && p[2].abs() >= SMASH_NET_GAP {
                            self.marks.push([p[0], p[2]]);
                            self.whose.push(c.3);
                            c.2 = PLACED;
                        } else {
                            c.2 = GAVE_UP;
                        }
                        self.pending -= 1;
                    }
                    _ => {}
                }
            }
            if self.pending == 0 {
                break;
            }
            i += 1;
        }
        self.next = i;
        before == 0 && !self.marks.is_empty()
    }

    /// Where the marker stands: the first point, or the midpoint of two.
    pub fn at(&self) -> Option<[f32; 2]> {
        match self.marks[..] {
            [a] => Some(a),
            [a, b, ..] => Some([0, 1].map(|k| ((F(a[k]) + b[k]) * 0.5).0)),
            [] => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lob from z = −10 toward +z: up at 0.1 m/frame, falling back under gravity.
    #[allow(clippy::float_arithmetic)] // test input built on the host FPU, not ported math
    fn lob(n: usize) -> Vec<PathEntry> {
        (0..n)
            .map(|i| {
                let t = i as f32;
                PathEntry { pos: [0.5, 1.0 + 0.1 * t - 0.001 * t * t, -10.0 + 0.2 * t], vel: [0.0, 0.1 - 0.002 * t, 0.2], bounces: 0 }
            })
            .collect()
    }

    #[test]
    fn smash_point_on_the_way_down() {
        let mut path = lob(120);
        let mut s = SmashSearch::new(&[[3.0, 2.5], [9.0, 2.0]]);
        // a frame's 15 entries: still rising
        assert!(!s.search(&path[..15]));
        assert!(s.at().is_none());
        assert!(s.search(&path));
        // first below 2.5 falling at t = 82; the point is the entry before (t = 81)
        assert_eq!(s.at(), Some([0.5, path[81].pos[2]]));
        // the second never reaches its top: it gives up at the bounce
        path.push(PathEntry { bounces: 1, ..path[119] });
        assert!(!s.search(&path));
        assert_eq!((s.marks.len(), s.pending), (1, 0));
    }

    /// B678: each point remembers the player its candidate was searched for, in the order they are placed.
    #[test]
    fn points_remember_their_player() {
        let mut s = SmashSearch::of(&[([9.0, 2.0], Some(3)), ([3.0, 2.0], None), ([3.0, 2.5], Some(1))]);
        s.search(&lob(120));
        assert_eq!(s.marks.len(), 2);
        assert_eq!(s.whose, [Some(1), None]);
    }

    #[test]
    fn no_point_coming_toward_the_net() {
        // the same lob mirrored to the −z side: moving −z it is placed, moving +z (toward the net) not
        let away: Vec<PathEntry> = lob(120).into_iter().map(|e| PathEntry { pos: [e.pos[0], e.pos[1], -e.pos[2]], vel: [0.0, e.vel[1], -0.2], ..e }).collect();
        let toward: Vec<PathEntry> = away.iter().map(|e| PathEntry { vel: [0.0, e.vel[1], 0.2], ..*e }).collect();
        let (mut s, mut t) = (SmashSearch::new(&[[3.0, 2.5]]), SmashSearch::new(&[[3.0, 2.5]]));
        assert!(s.search(&away));
        assert!(!t.search(&toward));
        assert_eq!(t.pending, 0);
    }
}

/// The racket-impact effect's scale for shot kind `shot` (`shot::kind`) from the ball's velocity as the shot
/// leaves: twice the speed for topspin and flat shots, 1 otherwise.
pub fn impact_scale(shot: i32, vel: [f32; 3]) -> f32 {
    if shot != kind::TOPSPIN && shot != kind::FLAT {
        return 1.0;
    }
    let [x, y, z] = fs(vel);
    ((x * x + y * y + z * z).sqrt() * 2.0).0
}

/// The racket-impact effect's world matrix (rows x, y, z, translation): z along the ball's velocity `vel` (its w
/// scaled alike), x level (up × z), y = z × x, at the ball's position `pos`, fixed as the shot leaves.
pub fn impact_matrix(vel: [f32; 4], pos: [f32; 3]) -> [[f32; 4]; 4] {
    let len = |[x, y, z]: [F; 3]| 1.0 / (x * x).madd(y, y).madd(z, z).sqrt();
    let v = fs(vel);
    let q = len([v[0], v[1], v[2]]);
    let [x, y, z, w] = v.map(|c| c * q);
    let place = [pos[0], pos[1], pos[2], 1.0];
    if y.abs() >= 0.999999 {
        // ponytail: straight up/down never happens off a racket; the game turns a quarter turn about x
        let (s, neg) = if y < 0.0 { (1.0, -1.0) } else { (-1.0, 1.0) };
        return [[1.0, 0.0, 0.0, 0.0], [0.0, 0.0, s, 0.0], [0.0, neg, 0.0, 0.0], place];
    }
    let a = [z * 1.0 - y * 0.0, x * 0.0 - z * 0.0, y * 0.0 - x * 1.0];
    let b = [y * a[2] - z * a[1], z * a[0] - x * a[2], x * a[1] - y * a[0]];
    let (qa, qb) = (len(a), len(b));
    [
        f32s([a[0] * qa, a[1] * qa, a[2] * qa, qa * 0.0]),
        f32s([b[0] * qb, b[1] * qb, b[2] * qb, qb * 0.0]),
        f32s([x, y, z, w]),
        place,
    ]
}

/// Hit sparks: up to [`SPARKS`] billboards thrown off the ball as a shot leaves, each from a pre-rolled
/// [`Roll`] (the game re-rolls a quarter of them when a burst has died out).
pub const SPARKS: usize = 25;
/// The frames left below which a spark fades out (alpha `life/FADE`).
pub const SPARK_FADE: i32 = 20;

/// A full turn as [`Roll::draw`] scales its unit draw (2π rounded up).
const TURN: f32 = 6.283_185_5;

/// One pre-rolled spark: a turn about the shot direction and three uniforms in [0, 1) (spread, speed, life).
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Roll {
    pub turn: M4,
    pub u: [f32; 3],
}

impl Roll {
    /// A turn by `angle` about z (rows x, y; the game's sincos keeps sin ≥ 0 for angle ≥ 0, so it turns by under
    /// half a circle) and the three uniforms.
    pub fn new(angle: f32, u: [f32; 3]) -> Roll {
        Roll { turn: crate::world::mat_mul(&crate::world::IDENTITY, &crate::shot::rot_z(angle)), u }
    }

    /// One roll from four uniform draws: the angle (a unit times 2π), then the uniforms.
    pub fn draw(rng: &mut crate::rng::Mt) -> Roll {
        let angle = (F(rng.unit()) * TURN).0;
        Roll::new(angle, [rng.unit(), rng.unit(), rng.unit()])
    }

    /// Roll the table afresh from the sound generator: `all` (the reseed messages) redoes every roll, otherwise
    /// (a burst has died out) every fourth from a random one of the first four.
    pub fn reroll(rolls: &mut [Roll; SPARKS], all: bool, rng: &mut crate::rng::Mt) {
        let (start, step) = if all { (0, 1) } else { ((rng.next() >> 16 & 3) as usize, 4) };
        for r in rolls.iter_mut().skip(start).step_by(step) {
            *r = Roll::draw(rng);
        }
    }
}

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct Spark {
    pub pos: [f32; 4],
    pub vel: [f32; 4],
    /// Half the billboard's side.
    pub size: f32,
    /// Frames left; 0 = gone.
    pub life: i32,
}

/// Per shot kind (`shot::kind`): whether the burst scales with the ball's speed, then for a fixed burst its
/// forward offset, spread, speed range, speed exponent, size range; both: life range.
struct Burst {
    by_speed: bool,
    offset: f32,
    spread: f32,
    speed: [f32; 2],
    exponent: f32,
    size: [f32; 2],
}

const BURSTS: [Burst; 5] = {
    const fn b(by_speed: bool, size_lo: f32) -> Burst {
        Burst { by_speed, offset: 2.0, spread: 3.5, speed: [if by_speed { 0.1 } else { 0.3 }, if by_speed { 0.5 } else { 0.3 }], exponent: 1.1, size: [size_lo, if by_speed { 0.3 } else { size_lo }] }
    }
    // topspin, slice, flat, lob, drop
    [b(true, 0.1), b(false, 0.5), b(true, 0.1), b(false, 0.5), b(false, 0.4)]
};
/// A speed-scaled burst's speed range per unit of ball speed, and a fixed burst's base pace.
const BURST_SPEED: f32 = 0.16;
const FIXED_PACE: f32 = 0.33;
const LIFE: [i32; 2] = [10, 40];

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Sparks {
    pub sparks: [Spark; SPARKS],
    pub rolls: [Roll; SPARKS],
    /// A burst is playing (until its last spark dies).
    pub live: bool,
}

impl Sparks {
    pub fn new(rolls: [Roll; SPARKS]) -> Sparks {
        Sparks { sparks: [Spark::default(); SPARKS], rolls, live: false }
    }

    /// A reseed message (match start, change of ends, a new point after a point's end): every roll anew from `rng`
    /// and the burst stops.
    pub fn restart(&mut self, rng: &mut crate::rng::Mt) {
        Roll::reroll(&mut self.rolls, true, rng);
        self.live = false;
    }

    /// Throw a burst for shot kind `shot` (`smash`: the hitter's smash branch) from the ball at `pos` moving
    /// `vel`: sparks 0..n restart, any older ones past n play on.
    pub fn start(&mut self, shot: i32, smash: bool, pos: [f32; 4], vel: [f32; 4]) {
        self.live = true;
        let b = &BURSTS[shot.clamp(kind::TOPSPIN, kind::DROP) as usize];
        let [x, y, z, _] = fs(vel);
        let speed = (y * y).madd(x, x).madd(z, z).sqrt();
        let (n, offset, spread, lo, hi, size_lo, size_hi, base) = if smash || b.by_speed {
            let n = (F::ZERO + 5.0).madd(40.0, speed);
            let n = if SPARKS as f32 <= n { SPARKS } else { n.0 as usize };
            let sp = F(BURST_SPEED) * speed;
            let lo = 0.1 + sp;
            (n, 0.5 + speed, 6.0 * speed, lo, 0.3 + sp, lo, (F::ZERO + 0.3).madd(0.5, speed), speed)
        } else {
            let [offset, spread, lo, hi, size_lo, size_hi] =
                fs([b.offset, b.spread, b.speed[0], b.speed[1], b.size[0], b.size[1]]);
            (SPARKS, offset, spread, lo, hi, size_lo, size_hi, F(FIXED_PACE))
        };
        let (range, size_range) = (hi - lo, size_hi - size_lo);
        let mut m = impact_matrix(vel, [pos[0], pos[1], pos[2]]);
        m[3] = std::array::from_fn(|k| (F::ZERO + pos[k]).madd(m[2][k], offset).0);
        let pace = if b.exponent > 0.0 { F(crate::libm::powf(base.0, b.exponent)) } else { base };
        for (s, r) in self.sparks[..n].iter_mut().zip(&self.rolls) {
            m = std::array::from_fn(|i| crate::vu0::transform(&m, r.turn[i]));
            let u = F(r.u[0]);
            let d: [F; 4] = std::array::from_fn(|k| (F::ZERO + m[3][k]).madd(F(m[0][k]) * u, spread) - pos[k]);
            let q = 1.0 / (d[1] * d[1]).madd(d[0], d[0]).madd(d[2], d[2]).sqrt();
            let v = (F::ZERO + lo).madd(r.u[1], range) * pace;
            *s = Spark {
                pos,
                vel: f32s(d.map(|c| c * q * v)),
                size: ((F::ZERO + size_lo).madd(1.0 - u, size_range) / 2.0).0,
                life: (F::ZERO + LIFE[0] as f32).madd(r.u[2], (LIFE[1] - LIFE[0]) as f32).0 as i32,
            };
        }
    }

    /// One frame: every spark ages, moves and slows; when none is left the burst ends and a quarter of the table
    /// is rolled afresh from `rng` (the sound generator).
    pub fn tick(&mut self, rng: &mut crate::rng::Mt) {
        if !self.live {
            return;
        }
        let mut any = false;
        for s in self.sparks.iter_mut().filter(|s| s.life > 0) {
            s.life -= 1;
            if s.life > 0 {
                any = true;
                s.pos = std::array::from_fn(|k| (F(s.pos[k]) + s.vel[k]).0);
                s.vel = s.vel.map(|c| (F(c) * 0.9).0);
                s.size = (F(s.size) * 0.95).0;
            }
        }
        if !any {
            self.live = false;
            Roll::reroll(&mut self.rolls, false, rng);
        }
    }
}

/// A swing's trail: two points along the racket (its y axis at 0.47 and 0.93 from the grip) sampled every frame of
/// the swing, drawn as a ribbon fading in and out, swept by a B-spline whose tail catches up with the racket.
pub const TRAIL_POINTS: usize = 120;
/// The soft follow-throughs a swing may turn into without ending its trail (`motion::soft_follow`'s `f_w`, `b_w`).
const SOFT_FOLLOWS: [i32; 2] = [0x1c, 0x1d];

#[derive(Clone, Default)]
pub struct Trail {
    /// Inner and outer point per sample; the newest sits at `count - 1`.
    pub points: Vec<[[f32; 4]; 2]>,
    /// Samples kept (the last one is overwritten while the racket stays within 0.01 of it).
    stored: usize,
    pub live: bool,
    /// Frames left and the trail's length in frames.
    pub life: i32,
    pub length: i32,
    /// The swing's motion: the trail ends when another starts (bar the two follow-throughs).
    motion: i32,
    /// How far back the tail reaches (1 = the first sample), the width and the alpha at the racket (0–255 of 128).
    pub reach: f32,
    pub width: f32,
    pub alpha: f32,
    pub count: usize,
}

impl Trail {
    /// A swing of `motion` starts with `frames` of it left to play.
    pub fn start(&mut self, motion: i32, frames: i32) {
        *self = Trail { points: std::mem::take(&mut self.points), live: true, life: frames, length: frames, motion, ..Default::default() };
        self.points.clear();
    }

    /// One frame with the player playing `motion` and the racket at `racket` (rows; y and translation used).
    pub fn tick(&mut self, motion: i32, racket: &M4) {
        if !self.live {
            return;
        }
        self.life -= 1;
        // the game samples on after either end, but never draws it
        if self.life == 0 || (motion != self.motion && !SOFT_FOLLOWS.contains(&motion)) {
            self.live = false;
            return;
        }
        self.motion = motion;
        if self.stored >= TRAIL_POINTS {
            return;
        }
        let at = |c: f32| std::array::from_fn(|k| (F::ZERO + racket[3][k]).madd(racket[1][k], c).0);
        let p = [at(0.47), at(0.93)];
        let dist = |a: [f32; 4], b: [f32; 4]| {
            let d: [F; 3] = std::array::from_fn(|k| F(a[k]) - b[k]);
            (d[1] * d[1]).madd(d[0], d[0]).madd(d[2], d[2]).sqrt()
        };
        let close = self.stored > 0 && dist(self.points[self.stored - 1][1], p[1]) <= 0.01;
        self.points.truncate(self.stored);
        self.points.push(p);
        if !close {
            self.stored += 1;
        }
        self.count = self.points.len();
        if self.count < 2 {
            return;
        }
        // fade in over the first 30% of the swing, out over the last 40%; a fast racket draws brighter
        let (life, length) = (self.life, self.length);
        // a trail started with no frames left (a rollback restoring a swing past its end) never ends at 0 and
        // divides by 0 here: the game's `div` doesn't trap, so it gets the EE's quotient (see `ee_div`)
        let (rise, fall) = ((F(length as f32) * 0.3).0 as i32, (F(length as f32) * 0.4).0 as i32);
        let a = if length - life < rise {
            ee_div((length - life) * 128, rise) as f32
        } else if life < fall {
            ee_div(life * 128, fall) as f32
        } else {
            128.0
        };
        let n = self.count;
        let a = (F::ZERO + a).madd(dist(self.points[n - 1][1], self.points[n - 2][1]), 64.0);
        self.alpha = if a <= 255.0 { a.0 } else { 255.0 };
        self.reach = (F(life as f32) / length as f32).0;
        let x = std::f32::consts::PI * F(crate::libm::powf((1.0 - F(self.reach)).0, 0.5));
        if (-F(std::f32::consts::PI)..=F(std::f32::consts::PI)).contains(&x) {
            self.width = (0.5 * F(table_sin(x.0))).0;
            self.reach = crate::libm::powf(self.reach, 0.5);
        }
    }

    /// The ribbon to draw, tail to racket: per row its inner and outer edge, texture v and alpha (0–255 of 128).
    pub fn ribbon(&self) -> Vec<([f32; 3], [f32; 3], f32, f32)> {
        let n = self.count;
        if !self.live || n < 2 {
            return vec![];
        }
        let rows = 2 * n - 1;
        (0..rows)
            .map(|i| {
                let t = F(i as f32) / (rows - 1) as f32;
                let back = 1.0 - t;
                let [a, b] = if i == rows - 1 {
                    self.points[n - 1]
                } else {
                    spline((back * self.reach * -F((n - 1) as f32) + (n - 1) as f32).0, &self.points)
                };
                let d: [F; 3] = std::array::from_fn(|k| F(b[k]) - a[k]);
                let s = back * self.width / (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                (
                    std::array::from_fn(|k| (F(a[k]) - d[k] * s).0),
                    std::array::from_fn(|k| (F(b[k]) + d[k] * s).0),
                    (0.98 * t).0,
                    (self.alpha * t).0,
                )
            })
            .collect()
    }
}

/// The EE's `div` quotient: by 0 it is 1 for a negative dividend, −1 otherwise (no trap; PCSX2 alike).
pub fn ee_div(a: i32, b: i32) -> i32 {
    match b {
        0 => if a < 0 { 1 } else { -1 },
        _ => a.wrapping_div(b),
    }
}

/// The game's sample spline at `x` (in samples): a uniform cubic B-spline, its first two spans weighted to start on
/// the first sample, ends clamped.
fn spline(x: f32, p: &[[[f32; 4]; 2]]) -> [[f32; 4]; 2] {
    let i = x as usize;
    let u = F(x) - i as f32;
    let (u2, u3, v) = (u * u, u * u * u, 1.0 - u);
    let [w0, w1, w2, w3] = match i {
        0 => [v * v * v, 3.0 * u + (21.0 * u3 / 12.0 - 9.0 * u2 / 2.0), -11.0 * u3 / 12.0 + 3.0 * u2 / 2.0, u3 / 6.0],
        1 => [v * v * v * 0.25, u / 4.0 + (7.0 * u3 / 12.0 - 5.0 * u2 / 4.0) + 0.5833333, u / 2.0 - u3 / 2.0 + u2 / 2.0 + 0.1666666, u3 * 0.1666666],
        _ => [v * v * v * 0.1666666, u3 * 0.5 - u2 + 0.6666667, (u - u3 + u2 + 0.33333334) * 0.5, u3 * 0.1666666],
    };
    let last = p.len() - 1;
    // ponytail: a trail with no frames left (reach ±max) samples far outside; held to the samples (the game reads
    // past its buffer there, draw only)
    let i = i.min(last);
    let q = [p[i.saturating_sub(1)], p[i], p[(i + 1).min(last)], p[(i + 2).min(last)]];
    std::array::from_fn(|e| {
        std::array::from_fn(|k| (w0 * q[0][e][k] + w1 * q[1][e][k] + w2 * q[2][e][k] + w3 * q[3][e][k]).0)
    })
}

/// The ball's flight ribbon: the ball's positions since the last hit (a ring of 50; a sample in line with the two
/// before it, or within 0.01 of the last kept one, moves the last instead), drawn in the shot kind's colour.
pub const FLIGHT_POINTS: usize = 50;

/// The ribbon colour (RGBA, 128 = full) by shot kind (`shot::kind`), then the smash ([`SMASH_COLOUR`]).
// ponytail: the game also has a second smash colour (128, 116, 34, 128) for a mode flag the port doesn't have
pub const FLIGHT_COLOURS: [u32; 6] = [0x3e0e7f46, 0x80300846, 0x33338046, 0x27802746, 0x800c8046, 0x757d4146];
const SMASH_COLOUR: usize = 5;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Flight {
    #[serde(with = "crate::big")]
    pub points: [[f32; 4]; FLIGHT_POINTS],
    /// Samples held, the oldest and the next slot to write.
    pub count: usize,
    pub tail: usize,
    pub head: usize,
    pub live: bool,
    /// `FLIGHT_COLOURS` entry.
    pub colour: u32,
    /// The ball's speed (per frame) at the last sample.
    pub speed: f32,
}

impl Default for Flight {
    fn default() -> Self {
        Flight { points: [[0.0; 4]; FLIGHT_POINTS], count: 0, tail: 0, head: 0, live: false, colour: 0, speed: 0.0 }
    }
}

impl Flight {
    /// A hit: the ribbon starts afresh in the shot's colour.
    pub fn start(&mut self, shot: i32, smash: bool) {
        let colour = FLIGHT_COLOURS[if smash { SMASH_COLOUR } else { shot.clamp(kind::TOPSPIN, kind::DROP) as usize }];
        *self = Flight { points: self.points, live: true, colour, ..Default::default() };
    }

    /// One frame of the ball at `pos` moving at `vel`.
    pub fn tick(&mut self, pos: [f32; 4], vel: [f32; 4]) {
        if !self.live {
            return;
        }
        let n = FLIGHT_POINTS;
        let back = |i: usize, by: usize| (i + n - by) % n;
        let mut keep = true;
        if self.count > 1 {
            let j = back(self.head, 2);
            if self.count > 2 {
                let (a, b) = (self.points[j], self.points[back(j, 1)]);
                let d: [F; 3] = std::array::from_fn(|k| F(pos[k]) - a[k]);
                let e: [F; 3] = std::array::from_fn(|k| F(a[k]) - b[k]);
                let r = 1.0 / (e[2] * e[2] + e[0] * e[0] + e[1] * e[1]).sqrt();
                let e = e.map(|v| v * r);
                let c = [d[0] * e[1] - d[1] * e[0], d[2] * e[0] - d[0] * e[2], d[1] * e[2] - d[2] * e[1]];
                if (c[0] * c[0] + c[2] * c[2] + c[1] * c[1]).sqrt() < 0.05 {
                    keep = false;
                }
            }
            let a = self.points[j];
            let d: [F; 3] = std::array::from_fn(|k| F(pos[k]) - a[k]);
            if keep && (d[2] * d[2] + d[0] * d[0] + d[1] * d[1]).sqrt() < 0.01 {
                keep = false;
            }
        }
        if keep {
            self.points[self.head] = pos;
            self.head = (self.head + 1) % n;
            if self.count < n {
                self.count += 1;
            } else {
                self.tail = (self.tail + 1) % n;
            }
        } else {
            self.points[back(self.head, 1)] = pos;
        }
        let v = fs(vel);
        self.speed = (v[0] * v[0]).madd(v[1], v[1]).madd(v[2], v[2]).sqrt().0;
    }
}

/// The glow at the ball after a stroke (not a smash): `impactef_*` spinning about the flight, 30 frames, fading
/// out over the last 15.
pub const GLOW_FRAMES: i32 = 30;

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct Glow {
    pub life: i32,
    /// `impactef_*` by shot kind: flat shows topspin's and drop shows slice's.
    pub texture: usize,
}

impl Glow {
    pub fn start(&mut self, shot: i32) {
        let texture = match shot {
            kind::FLAT => kind::TOPSPIN,
            kind::DROP => kind::SLICE,
            k => k.clamp(kind::TOPSPIN, kind::DROP),
        };
        *self = Glow { life: GLOW_FRAMES, texture: texture as usize };
    }

    pub fn tick(&mut self) {
        self.life = (self.life - 1).max(0);
    }
}

/// What a bounce effect needs of one of the ball's contacts this frame (its contact record).
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Contact {
    pub point: [f32; 4],
    pub vel: [f32; 4],
    pub normal: [f32; 4],
    /// The material is the playing surface.
    pub court: bool,
}

/// Ball marks kept at once (the oldest goes) and the frames one stays.
pub const MARKS: usize = 20;
/// A mark's life in frames at 60 Hz ([`Bounce::for_build`]: 1500 at 50).
pub const MARK_LIFE: i32 = 1800;
const PUFFS: usize = 2;
const PUFF_LIFE: i32 = 20;
/// A wet court's first-bounce puff starts this big (a dry one 0.15) and every puff moves 0.01 a frame along +y (the
/// game's y points down, so toward and into the court: recorded on the European disc, B1126).
const WET_PUFF: f32 = 0.25;
const WET_RISE: f32 = 0.01;

/// A ball mark on the court: a ground quad stretched along the bounce by the ball's level speed.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Mark {
    /// Rows side, up, along the bounce, centre (0.01 below the court).
    pub m: [[f32; 4]; 4],
    pub life: i32,
    /// The ball's level speed into the bounce.
    pub len: f32,
    /// 128 fading to 0 over its life.
    pub alpha: f32,
}

/// A dust puff (court colour): a camera-facing quad growing and fading out over 20 frames.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Puff {
    pub pos: [f32; 4],
    pub life: i32,
    pub size: f32,
    grow: f32,
    pub alpha: f32,
    fade: f32,
    /// Born this frame: left as is.
    fresh: bool,
}

impl Puff {
    fn new(pos: [f32; 4], size: f32, grow: f32) -> Puff {
        let life = PUFF_LIFE as f32;
        Puff {
            pos,
            life: PUFF_LIFE,
            size,
            grow: (F(grow) / life).0,
            alpha: 128.0,
            fade: (-(F(128.0) / life)).0,
            fresh: true,
        }
    }

    /// One frame; false once it has died out.
    fn tick(&mut self, mut more: impl FnMut(&mut Puff)) -> bool {
        if std::mem::take(&mut self.fresh) {
            return true;
        }
        self.size = (F(self.size) + self.grow).0;
        self.alpha = (F(self.alpha) + self.fade).0;
        more(self);
        self.life -= 1;
        self.life >= 1
    }
}

/// The ball's bounce effects: on the first bounce off the court a mark and a puff of dust, and the `ballbound` ring
/// model lying in the bounce; a second bounce puffs again. A smash landing (more than one player, 85 km/h or more)
/// plays the court's `chakudan` crater model instead, with a drifting dust cloud and no mark.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Bounce {
    pub marks: Vec<Mark>,
    pub puffs: Vec<Puff>,
    /// The smash dust cloud, its level drift and speed.
    pub dust: Option<(Puff, [f32; 4], f32)>,
    pub ring: Effect,
    /// The ring's world matrix: turned to lie in the bounce surface, at the bounce.
    pub ring_at: [[f32; 4]; 4],
    pub crater: Effect,
    /// The crater's world matrix: rows side, up, along the bounce, at the bounce.
    pub crater_at: [[f32; 4]; 4],
    /// Marks age (in play); held marks stay.
    pub fading: bool,
    /// The court raises dust (`BounceLook::puffs`): puffs only animate on such courts, or in rain.
    pub puffing: bool,
    /// Bounces seen so far this flight.
    seen: i32,
    /// It rained as the point was set up (`set_up`): puffs are spray, bigger and rising; a smash landing puffs instead
    /// of raising its dust cloud; a court bounce shows the `run/spray` model in the ring's place.
    #[serde(default)]
    pub wet: bool,
    /// The ball has struck a player this point: the ring shows half as big again.
    #[serde(default)]
    pub body_hit: bool,
    /// The `run/spray` model ([`Bounce::with_spray`]) and whether it is the one in the ring's place.
    #[serde(default)]
    pub spray: Option<Effect>,
    #[serde(default)]
    pub spraying: bool,
    /// The build it plays by ([`Bounce::for_build`]): a mark's life in frames.
    #[serde(default)]
    pub build: crate::build::Build,
}

impl Bounce {
    pub fn new(ring: Effect, crater: Effect, puffing: bool) -> Bounce {
        let z = [[0.0; 4]; 4];
        Bounce { marks: vec![], puffs: vec![], dust: None, ring, ring_at: z, crater, crater_at: z, fading: false, puffing, seen: 0, wet: false, body_hit: false, spray: None, spraying: false, build: crate::build::Build::Us }
    }

    /// The `run/spray` model a wet court's bounce shows instead of the ring.
    pub fn with_spray(mut self, spray: Effect) -> Bounce {
        self.spray = Some(spray);
        self
    }

    /// The bounce effects as `build` plays them. The European program gives a mark 1500 frames (30 s at 50 Hz, as
    /// the US 1800 at 60) and plays the ring, crater and spray models at its rate (`Effect::for_build`); the puffs
    /// keep their 20 frames. Call after [`Bounce::with_spray`].
    pub fn for_build(mut self, build: crate::build::Build) -> Bounce {
        self.build = build;
        self.ring = self.ring.for_build(build);
        self.crater = self.crater.for_build(build);
        self.spray = self.spray.map(|s| s.for_build(build));
        self
    }

    /// A mark's life in frames.
    fn mark_life(&self) -> i32 {
        self.build.frames(MARK_LIFE)
    }

    /// A point is set up: `wet` whether it rains now (the weather's two rain states).
    pub fn set_up(&mut self, wet: bool) {
        self.wet = wet;
    }

    /// Puffs show and age: on a dusty court, or a wet one.
    fn puffs_show(&self) -> bool {
        self.puffing || self.wet
    }

    fn puff(&mut self, p: Puff) {
        // a court without dust (the indoor hall's) shows none: its puffs never age, so one stayed at the last bounce
        if !self.puffs_show() {
            return;
        }
        if self.puffs.len() == PUFFS {
            self.puffs.remove(0);
        }
        self.puffs.push(p);
    }

    /// One frame of the ball with `bounces` so far and its contact records (`contacts` empty when it has none);
    /// `smash` when a first bounce now would be a smash landing.
    pub fn tick(&mut self, bounces: i32, contacts: &[Contact], smash: bool) {
        let (mut ring, mut crater) = (false, false);
        if let Some(c) = contacts.first().filter(|_| bounces == 1 && self.seen != 1) {
            let mut p = c.point;
            let v: [F; 4] = std::array::from_fn(|k| F(p[k]) + c.vel[k] - p[k]);
            let q = 1.0 / (v[0] * v[0] + v[2] * v[2]).sqrt();
            let fwd = [(v[0] * q).0, 0.0, (v[2] * q).0, 0.0];
            let up = [0.0, 1.0, 0.0, 0.0];
            let (u, w) = (fs(up), fs(fwd));
            let side = [(u[1] * w[2] - u[2] * 0.0).0, (u[2] * w[0] - u[0] * w[2]).0, (u[0] * 0.0 - u[1] * w[0]).0, 0.0];
            if c.court {
                p[1] = 0.0; // effects sit on the court plane
            }
            if c.court && smash {
                crater = true;
                self.crater.start();
                self.crater_at = [side, up, fwd, p];
                if self.wet {
                    self.puff(Puff::new(p, (F(WET_PUFF) * 2.0).0, (F(0.3) * 2.0).0));
                } else {
                    let d = Puff::new([p[0], 0.1, p[2], p[3]], (F(0.15) * 2.0).0, (F(0.3) * 2.0).0);
                    self.dust = Some((d, [fwd[0], 0.0, fwd[2], 0.0], 0.05));
                }
            } else if c.court {
                if self.marks.len() == MARKS {
                    self.marks.remove(0);
                }
                let len = (F(c.vel[0]) * c.vel[0] + F(c.vel[2]) * c.vel[2]).sqrt().0;
                self.marks.push(Mark {
                    m: [side, up, fwd, [p[0], -0.01, p[2], p[3]]],
                    life: self.mark_life(),
                    len,
                    alpha: 0.0,
                });
                self.puff(Puff::new(p, if self.wet { WET_PUFF } else { 0.15 }, 0.3));
            }
            if !self.crater.live {
                ring = true;
                let n = c.normal;
                let pitch = crate::libm::atan2f((-F(n[1])).0, (F(n[2]) * n[2]).madd(n[0], n[0]).sqrt().0);
                let m = world::mat_mul(&world::rot_x(pitch), &world::rot_y(crate::libm::atan2f(n[0], n[2])));
                let k = if self.body_hit { 1.5 } else { 1.0 };
                let row = |r: [f32; 4]| if self.body_hit { r.map(|v| (F(v) * k).0) } else { r };
                self.ring_at = [row(m[0]), row(m[1]), row(m[2]), [p[0], p[1], p[2], 1.0]];
                self.spraying = self.wet && c.court && !self.body_hit && self.spray.is_some();
                // one ring object: the model it shows is swapped, so the other stops
                if let Some(s) = self.spray.as_mut().filter(|_| self.spraying) {
                    self.ring.live = false;
                    s.start();
                } else {
                    self.spray.iter_mut().for_each(|s| s.live = false);
                    self.ring.start();
                }
            }
        }
        if let Some(c) = contacts.get(1).filter(|c| bounces == 2 && self.seen != 2 && c.court) {
            self.puff(Puff::new(c.point, if self.wet { 0.2 } else { 0.1 }, 0.2));
        }

        let (fading, life) = (self.fading, self.mark_life() as f32);
        self.marks.retain_mut(|m| {
            let before = m.life;
            m.life -= fading as i32;
            m.alpha = (F((before << 7) as f32) / life).0;
            m.life >= 0
        });
        if self.puffs_show() {
            let rise = if self.wet { WET_RISE } else { 0.0 };
            self.puffs.retain_mut(|p| {
                p.tick(|p| {
                    if rise != 0.0 {
                        p.pos[1] = (F(p.pos[1]) + rise).0;
                    }
                })
            });
        }
        if let Some((d, dir, speed)) = &mut self.dust {
            let alive = d.tick(|d| {
                d.pos = std::array::from_fn(|k| (F(dir[k]) * *speed + d.pos[k] + 0.0).0);
                *speed = (F(*speed) * 0.95).0;
            });
            if !alive {
                self.dust = None;
            }
        }
        if !ring {
            self.ring.tick();
            self.spray.iter_mut().for_each(Effect::tick);
        }
        if !crater {
            self.crater.tick();
        }
        self.seen = if contacts.is_empty() { 0 } else { bounces };
    }
}

/// The game's table sine: a quarter turn in 256 steps (sin rounded to six decimals; nine steps a millionth off),
/// read linearly between steps.
pub fn table_sin(x: f32) -> f32 {
    const STEPS_PER_RADIAN: f32 = 162.974_66; // 512 / π
    static TABLE: std::sync::OnceLock<[f32; 258]> = std::sync::OnceLock::new();
    let t = TABLE.get_or_init(sin_table);
    let (sign, mut x) = if x < 0.0 { (-1.0, -F(x)) } else { (1.0, F(x)) };
    if x > std::f32::consts::FRAC_PI_2 {
        x = std::f32::consts::PI - x;
    }
    let at = STEPS_PER_RADIAN * x;
    let i = at.0 as i32 as usize;
    (sign * (F::ZERO + t[i]).madd(at - i as f32, F(t[i + 1]) - t[i])).0
}

/// `table_sin`'s table, rebuilt in host f64: the game ships it as data.
#[allow(clippy::float_arithmetic)]
fn sin_table() -> [f32; 258] {
    std::array::from_fn(|i| {
        if i > 256 {
            return 0.0;
        }
        let off = match i {
            59 => -1.0,
            79 | 93 | 110 | 145 | 209 | 214 | 226 | 248 => 1.0,
            _ => 0.0,
        };
        (((musl::sin(i as f64 * std::f64::consts::PI / 512.0) * 1e6).round() + off) / 1e6) as f32
    })
}

/// Bits a bounce debris burst throws at most.
pub const BOUNCE_BITS: usize = 30;
/// A clod's fall a frame: 9.8 m/s² over 60² frames², times its row's `fall`.
const CLOD_GRAVITY: f32 = 0.002_722_222_4;
/// The European program's (50 Hz): 9.8 m/s² over 50² frames² (B1130).
const CLOD_GRAVITY_FIFTY: f32 = 0.003_92;

/// What the ball's bounce debris knows of the court: its flags (`FootCourt` grass, clay) and its disc number.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct DebrisCourt {
    pub grass: bool,
    pub clay: bool,
    pub court: usize,
}

/// The ball's bounce debris: on the flight's first bounce off the court (no player struck this point) a smash
/// landing throws a burst of clods (`par/tuti`) from the ball, up and along it, on any court. The clods fly, fall
/// and shrink until they reach the court. The first bounce also files the court's kind (blades on grass, clods on
/// clay), which only an instant replay's own bursts use: there the first bounce throws 30 clods on clay or 30 grass
/// blades on grass (not in the rain) too. Draws on the sound manager's generator, four words a clod (five a blade, and
/// three of the C library's `rand()` to spin it).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct BounceBits {
    /// This flight's first bounce has been looked at.
    seen: bool,
    /// The last first bounce's kind: −1 none, 0 clods, 1 blades.
    pub kind: i32,
    /// The smash burst's clods (`foot::Bit`: at `m[3]`, `size` half wide, texture cell `cell`) and whether it shows.
    pub smash: [crate::foot::Bit; BOUNCE_BITS],
    pub smash_live: bool,
    /// B984: an instant replay's first-bounce burst (`kind`'s clods or blades; a blade lies in its `m`) and whether it
    /// shows.
    #[serde(default)]
    pub bits: [crate::foot::Bit; BOUNCE_BITS],
    #[serde(default)]
    pub bits_live: bool,
    /// This frame's replay, set before each `tick`.
    #[serde(skip)]
    pub replay: Replayed,
    /// The build it plays by ([`BounceBits::for_build`]): how fast a clod falls a frame.
    #[serde(default)]
    pub build: crate::build::Build,
}

/// What a frame tells the bounce debris of an instant replay (all off in live play).
#[derive(Clone, Copy, Debug, Default)]
pub struct Replayed {
    /// An instant replay is showing: the first bounce throws the court's own burst.
    pub on: bool,
    /// The replay camera is on any shot but the wide tracking shots 6..=10 (close-ups included, and no shot at all):
    /// the smash burst's clods are smaller.
    pub far: bool,
    /// It rains (the point's set-up said so): no blades, unless a smash burst shows.
    pub wet: bool,
    /// The weather's wind, which blows the blades along at half strength.
    pub wind: [f32; 4],
    /// The C library's `rand()` (shared with the dive debris, `Feet::crand`): a blade's spins; the caller takes it
    /// back after the tick.
    pub crand: crate::rng::Rand,
}

impl BounceBits {
    /// The debris as `build` throws it: the European program pulls its clods down at 9.8 m/s² over its own 50²
    /// frames², so they fall as fast in real time and land in fewer frames; their other steps stay per frame.
    pub fn for_build(mut self, build: crate::build::Build) -> BounceBits {
        self.build = build;
        self
    }

    /// A clod's fall a frame, before its row's `fall`.
    fn gravity(&self) -> f32 {
        if self.build.fifty() { CLOD_GRAVITY_FIFTY } else { CLOD_GRAVITY }
    }

    /// A point is set up: the smash burst stops showing (its clods stay as they were).
    pub fn set_up(&mut self) {
        self.smash_live = false;
    }

    /// One frame of the ball: `bounces` so far, its first contact record (`None` while it has none), its position
    /// now, `body_hit` a player has been struck this point, `smash` a first bounce now is a smash landing (more than
    /// one player, a smash, 85 km/h or more). `rand` is the sound manager's generator.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(&mut self, t: &hst_data::exe::BounceDebris, dive: &hst_data::exe::Debris, ground: DebrisCourt, bounces: i32, first: Option<&Contact>, ball: [f32; 3], body_hit: bool, smash: bool, rand: &mut impl FnMut() -> u32) {
        if bounces == 0 {
            self.seen = false;
        }
        if bounces == 1 && !self.seen {
            self.seen = true;
            if let Some(c) = first.filter(|c| !body_hit && c.court) {
                self.kind = if ground.grass { 1 } else if ground.clay { 0 } else { -1 };
                if smash {
                    self.throw_smash(t, dive, ground.court, c.vel, ball, rand);
                }
                // the court's own burst (an instant replay's only): no clods while a smash burst shows
                match self.kind {
                    0 if !self.smash_live => self.throw_clods(t, dive, c.vel, ball, rand),
                    0 => {}
                    1 => self.throw_blades(t, dive, c.vel, ball, rand),
                    _ => self.bits_live = false,
                }
            }
        }
        self.age(t);
        self.age_bits(t);
    }

    /// An instant replay's clods: thrown from the ball along its way in.
    fn throw_clods(&mut self, t: &hst_data::exe::BounceDebris, dive: &hst_data::exe::Debris, vel: [f32; 4], ball: [f32; 3], rand: &mut impl FnMut() -> u32) {
        if !self.replay.on {
            return;
        }
        let row = t.rows[0];
        let n = (t.counts[0].max(0) as usize).min(BOUNCE_BITS);
        clods(&mut self.bits[..n], row, dive, vel, vel, ball, (F(row.size[0]), F(row.size[1])), rand);
        self.bits_live = true;
    }

    /// An instant replay's grass blades: dropped around the ball, pushed along its way in, each turned at random and
    /// spinning on.
    fn throw_blades(&mut self, t: &hst_data::exe::BounceDebris, dive: &hst_data::exe::Debris, vel: [f32; 4], ball: [f32; 3], rand: &mut impl FnMut() -> u32) {
        if !self.replay.on || self.replay.wet && !self.smash_live {
            return;
        }
        let row = t.rows[1];
        let n = (t.counts[1].max(0) as usize).min(BOUNCE_BITS);
        let span = |[lo, hi]: [f32; 2], x: u32| (F::ZERO + lo).madd((F(hi) - lo) * crate::ps2::utof(x), crate::rng::TWO_POW_M32);
        let crand = &mut self.replay.crand;
        // a spin (degrees, `lo..hi`) from the C library's generator: its word, low 11 bits cleared, over 2³¹
        let mut spin = |[lo, hi]: [f32; 2]| {
            let (lo, hi) = (F(lo) * crate::lines::DEG, F(hi) * crate::lines::DEG);
            (F::ZERO + lo).madd((hi - lo) * 4.656_613e-10, (crand.next() & 0xffff_f800) as i32 as f32).0
        };
        for s in &mut self.bits[..n] {
            // the throw's turn is drawn but a blade doesn't use it
            rand();
            s.alive = true;
            // half wide, picked from the top of the row's range down, as a clod is
            let r = F(crate::ps2::utof(rand())) * crate::rng::TWO_POW_M32;
            s.size = ((F::ZERO + row.size[0]).madd(F::ONE - r, F(row.size[1]) - row.size[0]) / 2.0).0;
            s.cell = dive.cells[1][(rand() >> 16 & 3) as usize];
            let z = spin(row.spin[2]);
            let y = spin(row.spin[1]);
            let x = spin(row.spin[0]);
            s.spin = [x, y, z, 0.0];
            s.m = crate::foot::euler(s.spin);
            s.vel = vel.map(|c| (F(c) * row.push).0);
            s.vel[1] = 0.0;
            s.m[3] = [ball[0], ball[1], ball[2], 1.0];
            s.m[3][0] = (F(s.m[3][0]) + span(row.offset[0], rand())).0;
            s.m[3][1] = (F(s.m[3][1]) + span(row.offset[1], rand())).0;
        }
        self.bits_live = true;
    }

    /// The replay burst flies on: clods fly, fall and shrink until they reach the court; blades drift with half the
    /// wind, sink, shrink and spin until they reach it. It stops showing once none is left.
    fn age_bits(&mut self, t: &hst_data::exe::BounceDebris) {
        if !self.bits_live {
            return;
        }
        let blades = self.kind == 1;
        let row = t.rows[blades as usize];
        let wind = self.replay.wind;
        let gravity = self.gravity();
        let mut any = false;
        for s in self.bits.iter_mut().filter(|s| s.alive) {
            any = true;
            if blades {
                s.m[3] = std::array::from_fn(|k| (F(s.m[3][k]) + F(s.vel[k]).madd(wind[k], 0.5)).0);
                s.m[3][1] = (F(s.m[3][1]) + t.sink).0;
                s.vel = s.vel.map(|v| (F(v) * row.decay).0);
                s.size = (F(s.size) * row.shrink).0;
                s.m = world::mat_mul(&crate::foot::euler(s.spin), &s.m);
                s.alive = !(s.m[3][1] >= 0.0 || s.size < 0.0);
            } else {
                s.m[3] = std::array::from_fn(|k| (F(s.m[3][k]) + s.vel[k]).0);
                s.alive = s.m[3][1] < 0.0;
                s.vel = s.vel.map(|v| (F(v) * row.decay).0);
                s.vel[1] = (F(s.vel[1]) + F(row.fall) * gravity).0;
                s.size = (F(s.size) * row.shrink).0;
            }
        }
        self.bits_live = any;
    }

    /// The smash burst: clods thrown from the ball up and along its way in, bigger on the dusty courts.
    fn throw_smash(&mut self, t: &hst_data::exe::BounceDebris, dive: &hst_data::exe::Debris, court: usize, vel: [f32; 4], ball: [f32; 3], rand: &mut impl FnMut() -> u32) {
        let row = t.rows[0];
        // the hard and indoor courts throw smaller clods, and every replay shot but the wide tracking ones smaller still
        let base = if matches!(court, 4 | 7 | 11) { 2.5 } else { 3.0 };
        let scale = if self.replay.on && self.replay.far { F(base) - 0.5 } else { F(base) };
        let (lo, hi) = (F(row.size[0]) * scale, F(row.size[1]) * scale);
        let n = (t.counts[0].max(0) as usize).min(BOUNCE_BITS);
        clods(&mut self.smash[..n], row, dive, [vel[0], -1.0, vel[2], vel[3]], vel, ball, (lo, hi), rand);
        self.smash_live = true;
    }
}

/// Clods thrown from `ball` along `dir` into `bits`: each turns the throw about its way out by a random angle (the
/// turns add up), heads out to `reach` and up to `spread` across, at a speed from `vel`'s across-court speed (raised to
/// the row's `power`), never downward nor slower upward than the least lift; sized in `lo..hi` by how far across.
#[allow(clippy::too_many_arguments)]
fn clods(bits: &mut [crate::foot::Bit], row: hst_data::exe::DebrisRow, dive: &hst_data::exe::Debris, dir: [f32; 4], vel: [f32; 4], ball: [f32; 3], (lo, hi): (F, F), rand: &mut impl FnMut() -> u32) {
    let o = [ball[0], ball[1], ball[2], 1.0];
    let b = impact_matrix(dir, [0.0; 3]);
    let mut basis = [b[0], b[1], b[2], std::array::from_fn(|k| (F::ZERO + o[k]).madd(b[2][k], row.reach).0)];
    let unit = |x: u32| F(crate::ps2::utof(x)) * crate::rng::TWO_POW_M32;
    let mut reach = (F(vel[2]) * vel[2]).madd(vel[0], vel[0]).sqrt();
    if row.power > 0.0 {
        reach = F(crate::libm::powf(reach.0, row.power));
    }
    for s in bits {
        // each clod turns the throw on about its way out by a random angle
        basis = world::mat_mul(&crate::shot::rot_z((unit(rand()) * world::TWO_PI).0), &basis);
        let r = unit(rand());
        let d: [F; 4] = std::array::from_fn(|i| (F::ZERO + basis[3][i]).madd(F(basis[0][i]) * r, row.spread) - o[i]);
        let q = F::ONE / (d[1] * d[1]).madd(d[0], d[0]).madd(d[2], d[2]).sqrt();
        let [slow, fast] = row.speed;
        let m = reach * (F::ZERO + slow).madd(F(fast) - slow, unit(rand()));
        s.alive = true;
        s.vel = d.map(|c| (c * q * m).0);
        let y = if s.vel[1] > 0.0 { (-F(s.vel[1])).0 } else { s.vel[1] };
        s.vel[1] = if dive.lift <= y { y } else { dive.lift };
        s.size = ((F::ZERO + lo.0).madd(F::ONE - r, hi - lo) / 2.0).0;
        s.m[3] = o;
        s.cell = dive.cells[0][(rand() >> 16 & 3) as usize];
    }
}

impl BounceBits {
    /// The replay burst's clods showing (none while it's blades or gone).
    pub fn replayed_clods(&self) -> impl Iterator<Item = &crate::foot::Bit> {
        self.bits.iter().filter(move |s| self.bits_live && self.kind == 0 && s.alive)
    }

    /// The replay burst's blades showing, with their places in the burst.
    pub fn replayed_blades(&self) -> impl Iterator<Item = (usize, &crate::foot::Bit)> {
        self.bits.iter().enumerate().filter(move |(_, s)| self.bits_live && self.kind == 1 && s.alive)
    }

    /// The smash burst's clods fly, fall and shrink; it stops showing once none is left.
    fn age(&mut self, t: &hst_data::exe::BounceDebris) {
        if !self.smash_live {
            return;
        }
        let row = t.rows[0];
        let gravity = self.gravity();
        let mut any = false;
        for s in self.smash.iter_mut().filter(|s| s.alive) {
            any = true;
            s.m[3] = std::array::from_fn(|k| (F(s.m[3][k]) + s.vel[k]).0);
            s.alive = s.m[3][1] < 0.0;
            s.vel = s.vel.map(|v| (F(v) * row.decay).0);
            s.vel[1] = (F(s.vel[1]) + F(row.fall) * gravity).0;
            s.size = (F(s.size) * row.shrink).0;
        }
        self.smash_live = any;
    }
}

#[cfg(test)]
mod bounce_bits_tests {
    use super::*;
    use hst_data::exe::{BounceDebris, Debris, DebrisRow};

    fn tables() -> (BounceDebris, Debris) {
        let clods = DebrisRow { reach: 2.0, spread: 3.5, speed: [0.1, 0.5], power: 1.1, decay: 1.0, size: [0.05, 0.1], shrink: 0.95, fall: 0.8, offset: [[0.0; 2]; 2], spin: [[0.0; 2]; 3], push: 0.0 };
        let t = BounceDebris { counts: [30, 30], rows: [clods, clods], sink: 0.0005 };
        let d = Debris { rows: [clods, clods], cells: [[[0, 0], [32, 0], [0, 32], [32, 32]]; 2], lift: -0.03, sink: 0.0005 };
        (t, d)
    }

    /// Draws spent over a flight landing on `court` ground; `smash`, `body_hit` as `BounceBits::tick` takes them.
    fn draws(court: bool, smash: bool, body_hit: bool) -> (usize, BounceBits) {
        let (t, d) = tables();
        let ground = DebrisCourt { grass: true, clay: false, court: 5 };
        let c = Contact { point: [1.0, 0.0, 5.0, 1.0], vel: [0.1, 0.3, 0.5, 0.0], normal: [0.0, -1.0, 0.0, 0.0], court };
        let (mut b, mut n, mut x) = (BounceBits::default(), 0, 1u32);
        let mut rand = || {
            n += 1;
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            x
        };
        for (bounces, first) in [(0, None), (1, Some(&c)), (1, Some(&c)), (2, Some(&c)), (0, None)] {
            b.tick(&t, &d, ground, bounces, first, [1.0, -0.05, 5.0], body_hit, smash, &mut rand);
        }
        (n, b)
    }

    #[test]
    fn a_smash_landing_throws_thirty_clods_once() {
        let (n, b) = draws(true, true, false);
        assert_eq!(n, 120);
        assert_eq!(b.kind, 1);
        assert!(b.smash.iter().all(|s| s.size > 0.0 && s.vel[1] <= 0.0));
        assert_eq!(draws(true, false, false).0, 0);
        assert_eq!(draws(false, true, false).0, 0);
        assert_eq!(draws(true, true, true).0, 0);
    }

    #[test]
    fn clods_fall_back_to_the_court_and_the_burst_stops() {
        let (_, mut b) = draws(true, true, false);
        let (t, _) = tables();
        assert!(b.smash_live);
        for _ in 0..600 {
            b.age(&t);
        }
        assert!(!b.smash_live && b.smash.iter().all(|s| !s.alive));
    }

    /// B984: a first bounce in an instant replay on a `grass` (else clay) court: the sound generator's draws, the C
    /// library `rand()`'s, and the debris after a frame.
    fn replayed(grass: bool, smash: bool, wet: bool, far: bool) -> (usize, usize, BounceBits) {
        let (mut t, d) = tables();
        t.rows[1] = DebrisRow { size: [0.2, 0.3], decay: 1.0, shrink: 0.95, offset: [[-0.45, 0.45], [-0.4, -0.05]], spin: [[-15.0, 15.0], [-10.0, 10.0], [-10.0, 10.0]], push: 0.1, ..t.rows[0] };
        let ground = DebrisCourt { grass, clay: !grass, court: if grass { 5 } else { 1 } };
        let c = Contact { point: [1.0, 0.0, 5.0, 1.0], vel: [0.1, 0.3, 0.5, 0.0], normal: [0.0, -1.0, 0.0, 0.0], court: true };
        let mut b = BounceBits { replay: Replayed { on: true, far, wet, ..Replayed::default() }, ..BounceBits::default() };
        let (mut n, mut x) = (0, 1u32);
        let mut rand = || {
            n += 1;
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            x
        };
        let start = b.replay.crand;
        b.tick(&t, &d, ground, 0, None, [1.0, -0.05, 5.0], false, false, &mut rand);
        b.tick(&t, &d, ground, 1, Some(&c), [1.0, -0.05, 5.0], false, smash, &mut rand);
        let (mut r, mut crand) = (start, 0);
        while r.0 != b.replay.crand.0 {
            r.next();
            crand += 1;
        }
        (n, crand, b)
    }

    #[test]
    fn a_replay_bounce_throws_the_courts_clods_or_blades() {
        // grass: 30 blades, five draws each and three of rand()'s, half the row's size wide, spinning and lying above the court
        let (n, crand, b) = replayed(true, false, false, false);
        assert_eq!((n, crand), (150, 90));
        assert!(b.bits_live && b.bits.iter().all(|s| s.alive && s.size >= 0.1 * 0.95 && s.size <= 0.15 && s.m[3][1] < 0.0 && s.vel[1] == 0.0));
        assert!(b.bits.iter().any(|s| s.spin != b.bits[0].spin));
        // clay: 30 clods, four draws each
        let (n, crand, b) = replayed(false, false, false, false);
        assert_eq!((n, crand), (120, 0));
        assert!(b.bits_live && b.bits.iter().all(|s| s.alive && s.vel[1] <= 0.0));
        // rain: no blades (unless a smash's clods show); a smash on clay throws only its own clods
        assert_eq!(replayed(true, false, true, false).0, 0);
        assert_eq!(replayed(true, true, true, false).0, 270);
        let (n, _, b) = replayed(false, true, false, false);
        assert!(n == 120 && b.smash_live && !b.bits_live);
        // live play throws neither
        let (t, d) = tables();
        let mut live = BounceBits::default();
        let c = Contact { point: [0.0; 4], vel: [0.1, 0.3, 0.5, 0.0], normal: [0.0; 4], court: true };
        let mut n = 0;
        live.tick(&t, &d, DebrisCourt { grass: true, clay: false, court: 5 }, 1, Some(&c), [0.0, -0.05, 0.0], false, false, &mut || {
            n += 1;
            7
        });
        assert!(n == 0 && !live.bits_live);
    }

    #[test]
    fn a_far_replay_shot_throws_smaller_smash_clods() {
        let (_, _, near) = replayed(false, true, false, false);
        let (_, _, far) = replayed(false, true, false, true);
        for (a, b) in near.smash.iter().zip(&far.smash) {
            // court 1's 3.0 against 2.5
            assert!((b.size / a.size - 2.5 / 3.0).abs() < 1e-3, "{} {}", a.size, b.size);
        }
    }

    #[test]
    fn replay_blades_settle_on_the_court() {
        let (t, _) = tables();
        let (_, _, mut b) = replayed(true, false, false, false);
        let mut frames = 0;
        while b.bits_live && frames < 5000 {
            b.age_bits(&t);
            frames += 1;
        }
        assert!(!b.bits_live && frames > 100, "{frames}");
    }
}
