//! The instant replay's pacing: the game's own replay skips (runs unseen and unheard) to just before the point's
//! highlighted shot, the last (B996), then slows the match down around it, each tick followed by in-between frames
//! the draws interpolate (`Time<Fixed>::overstep_fraction`), and plays the rest at full speed. One a button asked
//! for skips only to the serve's toss and plays at full speed (`plan`, B997). Only the clock changes: the
//! ticks the replay runs are the same, so the match and its generators are where they would be without it.
//!
//! The game's director (seen on slot 5's match point, research/journal/2026-10-12-p0b4d-instant-replay/4-PACE-FINAL)
//! ramps its slow-motion block across ticks (`ramp`), by a slow-motion row picked by the point's winning shot
//! (B1011, research/journal/2026-12-08-b1011-replay-slow-rows/SPEC.md): a won rally shot, a won smash, or none.

use super::Game;
use super::instant_replay::Start;
use bevy::prelude::*;
use std::time::Duration;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Pace>()
        .add_systems(FixedUpdate, (log.after(super::simulate), pace.after(super::instant_replay::run)));
    app.init_resource::<CatchUp>()
        .add_systems(RunFixedMainLoop, catch_up_resume.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop))
        .add_systems(FixedUpdate, catch_up_bank.after(pace));
    unseen::plugin(app);
}

mod unseen;

#[derive(Resource, Default, Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Pace {
    /// The point's shots: the tick each left the racket.
    shots: Vec<i32>,
    /// The last point's.
    last: Vec<i32>,
    /// A replay is paced: its shots.
    replay: Option<Vec<i32>>,
    /// B997: the tick the point's server last began a toss (a toss that falls is tossed again), and the last
    /// point's; whether the server was tossing the tick before.
    #[serde(default)]
    toss: Option<i32>,
    #[serde(default)]
    last_toss: Option<i32>,
    #[serde(default)]
    tossing: bool,
    /// B997: the playing replay's first shown tick, and how it slows down (B1011).
    #[serde(default)]
    from: (i32, Slow),
    /// B996: the ticks from the hitter's swing to the point's last shot (0 for a serve), and the last point's; each
    /// player's swing start and whether they swung the tick before.
    #[serde(default)]
    lead: i32,
    #[serde(default)]
    last_lead: i32,
    #[serde(default)]
    swing_from: [i32; 4],
    #[serde(default)]
    swinging: [bool; 4],
    /// B996: the playing replay's lead.
    #[serde(default)]
    replay_lead: i32,
    /// B1011: the point's last shot's hitter and whether it was a smash (as the replay camera's recorder files it),
    /// the point's winning shot as the replay camera marks it; the last point's.
    #[serde(default)]
    hit: Option<(i32, bool)>,
    #[serde(default)]
    mark: Mark,
    #[serde(default)]
    last_mark: Mark,
    #[serde(default)]
    posted: bool,
}

/// B1011: the point's winning shot, as the replay camera marks it: its last shot when its hitter won the point (never
/// an ace).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Mark {
    #[default]
    None,
    /// A rally shot (the recorder's kind 3).
    Shot,
    /// A smash (kind 6).
    Smash,
}

/// B1011: how a replay slows down: not at all (one asked for), around its marked shot, or at half speed from the
/// first drawn tick (no marked shot).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Slow {
    #[default]
    Full,
    Marked(Mark),
}

/// B1011: a ramp's ease: f(t) = (t ^ ((1 − t) ^ c2)) ^ c1 (t when c1 ≤ 0 or c2 < 0).
type Curve = (f32, f32);

/// B1011: a slow-motion row: its first half ×2 → ×X1 over n1 ticks (none when n1 is 0), then its second half
/// ×X2 → ×1 over n2 ticks (n2 0: the default lead-in, X2 the frame budget spread over the shot's lead), and the
/// ticks after the shot at which the replay camera cuts on and any slow-down stops.
struct Row {
    first: (i32, i32, Curve),
    second: (i32, i32, Curve),
    cut: Option<i32>,
}

/// The lead-in to a won rally shot (row 3): 62 frames over the hitter's swing, eased by t².
const SHOT_LEAD_IN: Row = Row { first: (0, 0, (0.0, 0.0)), second: (62, 0, (2.0, 0.0)), cut: Some(15) };
/// The won rally shot's hit (row 5): ×2 → ×6 over 3 ticks, back to ×1 over 13.
// ponytail: the original's row 4 (cut at +30) follows on when the close-up goes on to a second camera on the hit;
// our replay cameras have no such camera
const SHOT_HIT: Row = Row { first: (6, 3, (1.0, 0.0)), second: (6, 13, (1.0, 0.0)), cut: Some(15) };
/// The lead-in to a won smash (row 6): 120 frames over the swing, held slow, then ×2; nothing slowed at the hit.
const SMASH_LEAD_IN: Row = Row { first: (0, 0, (0.0, 0.0)), second: (120, 0, (30.0, 7.0)), cut: Some(15) };
/// A replay with no marked shot (row 8): one in-between frame on each of 101 ticks.
const HALF_SPEED: Row = Row { first: (2, 1, (1.0, 0.0)), second: (2, 100, (10.0, 0.0)), cut: None };

/// B1011: the in-between frames on tick k (0 … n − 1) of a ramp from ×a to ×b over n ticks.
pub(super) fn ramp(a: i32, b: i32, n: i32, (c1, c2): Curve, k: i32) -> u32 {
    use hst_sim::{musl::powf, ps2::{add, div, mul, sub}};
    // on the EE's FPU: its chop keeps 59 + 0.999999 below 60
    let (lo, hi) = ((a - 1).max(1) as f32, (b - 1).max(0) as f32);
    let (lo, hi) = if a < b { (lo, add(hi, 0.999999)) } else { (add(lo, 0.999999), add(hi, 0.999999)) };
    let t = div(k as f32, n as f32);
    let f = if c1 <= 0.0 || c2 < 0.0 { t } else { powf(powf(t, powf(sub(1.0, t), c2)), c1) };
    add(lo, mul(sub(hi, lo), f)) as u32
}

/// B1011: the in-between frames `k` ticks after `row` started, the highlighted shot's lead `lead`.
fn row_frames(row: &Row, lead: i32, k: i32) -> u32 {
    let (x1, n1, c) = row.first;
    if k < n1 {
        return ramp(2, x1, n1, c, k);
    }
    let (x2, n2, c) = match row.second {
        (budget, 0, c) => (budget / lead, lead, c),
        s => s,
    };
    if k - n1 < n2 { ramp(x2, 1, n2, c, k - n1) } else { 0 }
}

/// B996: the ticks the highlighted shot's lead-in runs: the hitter's swing (the close-up's pick, `replay_camera`),
/// else 2.
fn lead_ticks(lead: i32) -> i32 {
    if lead > 0 { lead } else { 2 }
}

/// B1011: the first tick drawn of a replay with no marked shot: 20 ticks before its last shot, never before the shot
/// ahead of it. B1159b: a point of just the serve (an ace) from 13 ticks before the serve, so the serve plays slowed.
fn unmarked_shown(shots: &[i32]) -> i32 {
    match shots {
        [.., before, shot] => (shot - 20).max(before + 1),
        [serve] => (serve - 13).max(2),
        [] => 0,
    }
}

/// The tick the replay's picture comes back at: the tick before the highlighted shot's lead-in (its hitter's swing,
/// `lead`), never before the shot ahead of it. B996: the highlighted shot is the point's last (the original's
/// second-to-last record: its shot recorder files the point's end as a record of its own), the one its close-up
/// films from the swing, so the close-up plays slowed.
fn shown(shots: &[i32], lead: i32) -> i32 {
    let back = lead_ticks(lead) + 1;
    match shots {
        [.., before, shot] => (shot - back).max(before + 1),
        [shot] => shot - back,
        [] => 0,
    }
}

/// B997: the replay's shown tick (the first drawn is the one before it, the run-up's last) and how it slows down, by
/// what started it (the original's replay start). The game's own replay shows its highlighted shot (`shown`), slowed
/// by the point's winning shot `mark` (B1011); with none, it shows the point's end (`unmarked_shown`; an ace
/// from before its serve) at half speed. A replay a button asked for plays at full speed up to its marked shot (`asked_slow`, B1025): with □ it is
/// first drawn 12 ticks after the toss began, with △ (again, or over) 15 before the serve, and a rally of more than 21
/// shots 21 before its 21st shot from the end (the original's 13, 14 and 20: it counts a tick before the tick runs,
/// we after). Never drawn before tick 1.
fn plan(start: Start, shots: &[i32], toss: Option<i32>, lead: i32, mark: Mark) -> (i32, Slow) {
    if start == Start::Highlight {
        let from = if mark == Mark::None { unmarked_shown(shots) } else { shown(shots, lead) };
        return (from, Slow::Marked(mark));
    }
    let from = if shots.len() > 21 {
        shots[shots.len() - 21] - 20
    } else if start == Start::Toss {
        toss.map_or(0, |t| t + 13)
    } else {
        shots.first().map_or(0, |serve| serve - 14)
    };
    (from.max(2), asked_slow(mark))
}

/// B1025: how a replay a button asked for slows down: around its marked shot as the game's own replay does (seen on
/// slot 4's □ replay of a won rally shot: its swing and hit held as the won rally shot's rows say), and not at all
/// with no marked shot (slot 3's □ replay of an ace played every tick a vsync), never the half-speed row.
fn asked_slow(mark: Mark) -> Slow {
    if mark == Mark::None { Slow::Full } else { Slow::Marked(mark) }
}

/// The in-between frames after replay tick `tick` (0 none) of a replay planned as `(from, slow)` (`plan`), the
/// highlighted shot's hitter swinging `lead` ticks before it. B1011: one row runs at a time, a row arming replacing
/// the one running; a row's cut, counted from the shot, stops it.
fn between(shots: &[i32], (from, slow): (i32, Slow), lead: i32, tick: i32) -> u32 {
    let Slow::Marked(mark) = slow else { return 0 };
    let shot = shots.last().copied().unwrap_or(0);
    let n = lead_ticks(lead);
    let rows: &[(i32, &Row)] = match mark {
        Mark::Shot => &[(shot - n, &SHOT_LEAD_IN), (shot, &SHOT_HIT)],
        Mark::Smash => &[(shot - n, &SMASH_LEAD_IN)],
        Mark::None => &[(from, &HALF_SPEED)],
    };
    let Some(&(at, row)) = rows.iter().rev().find(|r| tick >= r.0) else { return 0 };
    if row.cut.is_some_and(|c| tick >= shot + c) {
        return 0;
    }
    row_frames(row, n, tick - at)
}

impl Pace {
    /// The point's shots become the last point's (a replay of it starting before the next point files them); a
    /// replay starting, or starting over, is planned afresh (B997).
    pub(super) fn file(&mut self) {
        self.replay = None;
        if !self.shots.is_empty() {
            self.file_point();
        }
    }

    /// The point becomes the last point.
    fn file_point(&mut self) {
        self.last = std::mem::take(&mut self.shots);
        self.last_toss = self.toss.take();
        self.last_lead = std::mem::take(&mut self.lead);
        self.last_mark = std::mem::take(&mut self.mark);
        self.hit = None;
    }
}

/// Each shot leaving the racket (the rally's count going up), outside a replay; the count's reset files the point.
fn log(g: Res<Game>, mut p: ResMut<Pace>) {
    if g.instant.replaying {
        return;
    }
    if (g.shots as usize) < p.shots.len() {
        p.file_point();
    }
    // B996: each swing's start, for the shot's lead (as the replay camera's recorder keeps it)
    for (i, pl) in g.players.iter().enumerate().take(4) {
        let s = pl.swing.is_some();
        if s && !p.swinging[i] {
            p.swing_from[i] = g.instant.ticks;
        }
        p.swinging[i] = s;
    }
    // B997: the toss's first tick (the original's recorder notes it as the server starts the toss)
    let tossing = g.phase == super::Phase::Serve && g.serving.toss.is_some();
    if tossing && !p.tossing {
        p.toss = Some(g.instant.ticks);
    }
    p.tossing = tossing;
    if g.shots as usize > p.shots.len() {
        p.shots.push(g.instant.ticks);
        let h = usize::try_from(g.last_hitter).ok().filter(|&h| h < 4);
        p.lead = match h {
            Some(h) if g.shots > 1 => g.instant.ticks - p.swing_from[h],
            _ => 0,
        };
        // B1011: a smash is the ball's smash class, not the △ smash's kind nor a dive (the replay camera's recorder)
        p.hit = h.map(|h| (h as i32, g.shot.class == 3 && g.shot.kind != 1 && g.players[h].dive.is_none()));
    }
    mark(&g, &mut p);
}

/// B1011: when the point is decided, its winning shot is marked, as the replay camera marks it: the last shot of two
/// or more when its hitter is on the winner's side.
fn mark(g: &Game, p: &mut Pace) {
    let post = g.phase == super::Phase::Post;
    if post && !p.posted {
        p.mark = match p.hit {
            Some((h, smash)) if p.shots.len() >= 2 && h & 1 == g.post_winner & 1 => if smash { Mark::Smash } else { Mark::Shot },
            _ => Mark::None,
        };
    }
    p.posted = post;
}

/// While the replay skips, nothing is heard: `play_sounds` calls this once everything has queued the tick's sounds,
/// and holds the ball's whistle and the umpire's words off while it says so (B1178: as a system ordered only before
/// `play_sounds`, it ran ahead of `simulate` and dropped nothing, so the whole run-up played at once as the replay
/// started).
pub(super) fn hush(g: &mut Game, p: &Pace) -> bool {
    let skipping = p.skipping(g);
    if skipping {
        g.sounds.clear();
        g.cheers.clear();
        g.whooshes.retain(|w| w.0 > 1);
    }
    skipping
}

impl Pace {
    /// A replay is skipping: running unseen and unheard up to its first shown tick (B1143: voice lines too,
    /// `emote::play_lines`).
    pub(super) fn skipping(&self, g: &Game) -> bool {
        self.replay.is_some() && g.instant.replaying && g.instant.ticks < self.from.0
    }
}

/// End of each tick: the next tick's clock. Skipping, the fixed loop runs on within the frame; slowed, the next tick
/// comes after its in-between frames.
pub(super) fn pace(g: Res<Game>, mut p: ResMut<Pace>, mut virt: ResMut<Time<Virtual>>, mut fixed: ResMut<Time<Fixed>>, mut catch: Option<ResMut<CatchUp>>) {
    let p = &mut *p;
    if !g.instant.replaying {
        // B198: also when a rollback or resync restored a state from before the replay (no `replay` to take) with
        // the clock still slowed or sped up, else this peer crawls at 1/31 speed until the next replay
        if p.replay.take().is_some() || virt.relative_speed() != 1.0 {
            virt.set_relative_speed(1.0);
            virt.set_max_delta(Duration::from_millis(250));
        }
        return;
    }
    let planned = p.replay.is_none();
    if planned {
        // B1101: a replay starting (or starting over) drops what an earlier skip had still to catch up
        if let Some(c) = catch.as_deref_mut() {
            c.cancel(&mut fixed);
        }
        p.from = plan(g.instant.start, &p.last, p.last_toss, p.last_lead, p.last_mark);
        p.replay_lead = p.last_lead;
    }
    let shots = p.replay.get_or_insert_with(|| p.last.clone());
    let from = p.from.0;
    let tick = g.instant.ticks;
    if tick + 1 < from {
        if planned {
            // B996: the skip runs before the next draw: the frame the replay starts in doesn't show its serve
            let step = fixed.timestep();
            fixed.accumulate_overstep(step * (from - 1 - tick) as u32);
        }
        // ponytail: a frame's worth of real time runs a thousand ticks; the skip is a few hundred
        virt.set_relative_speed(1000.0);
        clamp_real(&mut virt, Duration::from_secs(1));
        return;
    }
    if tick + 1 == from {
        // the skip's last tick: the rest of the frame's time is thrown away, the picture shows from here
        let over = fixed.overstep();
        fixed.discard_overstep(over);
        if let Some(c) = catch.as_deref_mut() {
            c.owed = 0;
        }
    }
    let between = between(shots, p.from, p.replay_lead, tick);
    // B1101: ticks a skip still has to catch up aren't a long frame's to drop
    if between > 0 && catch.as_deref().is_none_or(|c| !c.resumed) {
        hold_banked(&mut fixed);
    }
    virt.set_relative_speed(1.0 / (between + 1) as f32);
    if tick + 1 == from {
        // B1022: the skip's hundreds of ticks make its frame long, and the next frame's clock would run that time
        // (250 ms, 15 ticks) at full speed in one go, slowed ticks too: it shows the first tick only
        let one = fixed.timestep();
        virt.set_max_delta(one);
    } else {
        // B1025: any long frame of the replay (an iPhone stalled 105 ms as one began) runs at most three ticks' time
        // (real time down to 20 fps), not 250 ms of it at full speed in one go
        clamp_real(&mut virt, fixed.timestep() * REPLAY_FRAME_TICKS);
    }
}

/// B1029b: what the replay cameras read of the playing replay's pacing (`replay_camera::hold`).
impl Pace {
    /// The playing replay's first drawn tick (the skip's last), once it is planned.
    pub(super) fn first_drawn(&self) -> Option<i32> {
        self.replay.as_ref().map(|_| self.from.0 - 1)
    }

    /// The game's own replay of a point with no marked shot: it shows the point's end at half speed.
    pub(super) fn half_speed(&self) -> bool {
        self.replay.is_some() && self.from.1 == Slow::Marked(Mark::None)
    }

    /// B1159b: the playing replay's serve when the point was just the serve (an ace), once it is planned.
    pub(super) fn ace_serve(&self) -> Option<i32> {
        match self.replay.as_deref()? {
            [serve] => Some(*serve),
            _ => None,
        }
    }

    /// The frames replay tick `tick` stays on screen (1 at full speed).
    pub(super) fn frames(&self, tick: i32) -> u32 {
        self.replay.as_ref().map_or(1, |shots| between(shots, self.from, self.replay_lead, tick) + 1)
    }
}

/// B1025: the most ticks' worth of real time one frame of a shown replay runs.
const REPLAY_FRAME_TICKS: u32 = 3;

/// B1025: a slowed tick waits its in-between frames even after a long frame: whole ticks of time the frame banked
/// at the speed before (at most `REPLAY_FRAME_TICKS`) are dropped instead of running the slowed ticks back to back in
/// it. More banked than a frame can bank is a skip ✕/○ asked for (`instant_replay`), left to run.
fn hold_banked(fixed: &mut Time<Fixed>) {
    let (step, over) = (fixed.timestep(), fixed.overstep());
    if over >= step && over <= step * (REPLAY_FRAME_TICKS + 1) {
        let part = Duration::from_nanos((over.as_nanos() % step.as_nanos()) as u64);
        fixed.discard_overstep(over - part);
    }
}

/// B1101: a replay's catch-up (its unseen run-up, a ✕/○ skip): ticks the clock is ahead of the picture by more than a
/// frame can bank. They run over as many frames as it takes, each frame spending at most `budget` of real time on
/// them (but at least `CATCH_UP_MIN` ticks, so a slow device still gets through), instead of all in one frame, which
/// froze the picture for up to seconds on a slow device. The frames in between show the fast-forward, as the
/// original's replays do. Only the clock changes: the same ticks run, in the same order. A manual clock (tests,
/// recorded clips) has no real frame time to protect: there it all runs in one frame unless a budget is set.
#[derive(Resource)]
pub(super) struct CatchUp {
    /// The most real time one frame spends catching up; `None`: `CATCH_UP_BUDGET` on the real clock, else no limit.
    pub(super) budget: Option<Duration>,
    /// Whole ticks still to catch up in later frames.
    owed: u32,
    /// This frame: its budget, when its fixed loop began, the ticks it ran, whether it took up owed ticks or ran a
    /// replay tick.
    limit: Duration,
    began: Option<web_time::Instant>,
    ran: u32,
    resumed: bool,
    replay: bool,
}

impl Default for CatchUp {
    fn default() -> Self {
        Self { budget: None, owed: 0, limit: Duration::MAX, began: None, ran: 0, resumed: false, replay: false }
    }
}

/// B1101: the real time a frame may spend catching up: most of a 60 Hz frame, the rest left for the draw.
const CATCH_UP_BUDGET: Duration = Duration::from_millis(12);
/// B1101: the fewest catch-up ticks a frame runs, budget spent or not: a 300-tick run-up takes at most ~40 frames.
const CATCH_UP_MIN: u32 = 8;

impl CatchUp {
    /// Nothing more to catch up: the owed ticks and the frame's banked time beyond a frame's worth are dropped.
    fn cancel(&mut self, fixed: &mut Time<Fixed>) {
        self.owed = 0;
        let (step, over) = (fixed.timestep(), fixed.overstep());
        if over > step * (REPLAY_FRAME_TICKS + 1) {
            let part = Duration::from_nanos((over.as_nanos() % step.as_nanos()) as u64);
            fixed.discard_overstep(over - part);
        }
    }
}

/// B1101: before each frame's fixed loop: the ticks owed from the frames before go back on the clock.
fn catch_up_resume(mut c: ResMut<CatchUp>, mut fixed: ResMut<Time<Fixed>>, clock: Option<Res<bevy::time::TimeUpdateStrategy>>) {
    let real = clock.is_none_or(|s| matches!(*s, bevy::time::TimeUpdateStrategy::Automatic));
    c.limit = c.budget.unwrap_or(if real { CATCH_UP_BUDGET } else { Duration::MAX });
    c.began = Some(web_time::Instant::now());
    (c.ran, c.replay) = (0, false);
    c.resumed = c.owed > 0;
    if c.resumed {
        let step = fixed.timestep();
        fixed.accumulate_overstep(step * std::mem::take(&mut c.owed));
    }
}

/// B1101: end of each tick: in a frame with a replay or a catch-up, once the frame has spent its budget, the whole ticks
/// still banked beyond a frame's worth wait for the next frame.
fn catch_up_bank(g: Res<Game>, mut c: ResMut<CatchUp>, mut fixed: ResMut<Time<Fixed>>) {
    c.ran += 1;
    c.replay |= g.instant.replaying;
    let (step, over) = (fixed.timestep(), fixed.overstep());
    let catching = c.resumed || over > step * (REPLAY_FRAME_TICKS + 1);
    let spent = c.began.is_none_or(|t| t.elapsed() >= c.limit);
    if !(c.replay || c.resumed) || !catching || c.ran < CATCH_UP_MIN || !spent || over < step {
        return;
    }
    let n = (over.as_nanos() / step.as_nanos()) as u32;
    fixed.discard_overstep(step * n);
    c.owed += n;
}

/// A frame runs at most `real` of real time, at whatever speed the clock runs. Bevy 0.20 caps the sped-up or slowed
/// delta instead of the real one, so the cap scales with the speed (P143); at speed 1 it is plain `max_delta`.
pub(super) fn clamp_real(virt: &mut Time<Virtual>, real: Duration) {
    virt.set_max_delta(real.mul_f64(virt.relative_speed_f64()));
}

#[cfg(test)]
const SHOT: Slow = Slow::Marked(Mark::Shot);

/// The skip, then the slow motion observed on slot 5's match point (the original's ticks there: shown from 313,
/// shot 316; frames per tick from its slow-motion block). Its records were 196, 293, 316 and the point's end at 360.
#[test]
fn the_match_point_paces_as_the_original() {
    let shots = [196, 293, 316];
    assert_eq!(shown(&shots, 2), 313);
    let frames: Vec<u32> = (313..=332).map(|t| between(&shots, (313, SHOT), 2, t) + 1).collect();
    assert_eq!(frames, [1, 31, 24, 2, 3, 5, 6, 6, 6, 5, 5, 5, 4, 4, 3, 3, 3, 2, 1, 1]);
}

/// B996: a replay whose winning shot's hitter swung 4 ticks before it, from the original (context/b996/run1, replay 9
/// on slot 5: the close-up cut in at tick 733, the shot at 737): the picture comes back the tick before the swing and
/// the lead-in spreads its 62 frames over the 4 swing ticks. The original held 732 for 2 vsyncs and 733 for 14 (its
/// shown tick holds a vsync longer, as on the match point); the rest frame for frame.
#[test]
fn a_longer_swing_spreads_the_lead_in() {
    let shots = [500, 640, 737];
    assert_eq!(shown(&shots, 4), 732);
    let frames: Vec<u32> = (733..=752).map(|t| between(&shots, (732, SHOT), 4, t) + 1).collect();
    assert_eq!(frames, [15, 15, 12, 8, 2, 3, 5, 6, 6, 6, 5, 5, 5, 4, 4, 3, 3, 3, 2, 1]);
}

/// B1011: a won smash's lead-in, from the original (context/b996/run1, slot 5): replay 1's 2-tick swing held 59, 10
/// vsyncs, replay 7's 16-tick swing 6, 7, 7, 7, 7, 7, 5, 4 then 2 seven times (each first slowed tick reads a vsync
/// short); then full speed through the smash, no hit ramp.
#[test]
fn a_smash_slows_only_on_its_swing() {
    let smash = Slow::Marked(Mark::Smash);
    let shots = [400, 500];
    let frames: Vec<u32> = (497..=503).map(|t| between(&shots, (497, smash), 2, t) + 1).collect();
    assert_eq!(frames, [1, 60, 10, 1, 1, 1, 1]);
    let frames: Vec<u32> = (483..=503).map(|t| between(&shots, (483, smash), 16, t) + 1).collect();
    assert_eq!(frames, [1, 7, 7, 7, 7, 7, 7, 5, 4, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1]);
}

/// B1011: a replay with no marked shot (the last shot lost the point, or an ace), from the original (context/b996/run1,
/// replay 4 on slot 5: 101 ticks held 2 vsyncs): half speed from the first drawn tick, 20 before the last shot (after
/// the shot ahead of it), for 101 ticks, then full speed.
#[test]
fn a_point_with_no_winning_shot_replays_at_half_speed() {
    let shots = [100, 200, 260];
    let (from, slow) = plan(Start::Highlight, &shots, None, 8, Mark::None);
    assert_eq!((from, slow), (240, Slow::Marked(Mark::None)));
    let frames: Vec<u32> = (239..=342).map(|t| between(&shots, (from, slow), 8, t) + 1).collect();
    assert_eq!(frames[0], 1);
    assert!(frames[1..102].iter().all(|&f| f == 2), "{frames:?}");
    assert_eq!(frames[102..], [1, 1]);
    assert_eq!(plan(Start::Highlight, &[100, 110], None, 0, Mark::None).0, 101);
}

/// B1159b: an ace's replay (a point of just the serve) shows the serve itself at half speed: the original on slot 3
/// (context/b1159b/run2, CPU aces past a still P1, serves at 252, 304, 258 and 239) is first held 13 ticks before the
/// serve (the last one 14: the first slowed tick's usual one-vsync jitter), then 101 ticks at 2 vsyncs, the serve among
/// them; ours used to start after the serve, 20 ticks before the point was decided.
#[test]
fn an_ace_replays_its_serve_in_slow_motion() {
    for serve in [252, 304, 258, 239] {
        let (from, slow) = plan(Start::Highlight, &[serve], None, 0, Mark::None);
        assert_eq!(from, serve - 13, "serve at {serve}");
        let frames: Vec<u32> = (from - 1..=from + 101).map(|t| between(&[serve], (from, slow), 0, t) + 1).collect();
        assert_eq!(frames[0], 1);
        assert!(frames[1..102].iter().all(|&f| f == 2), "{frames:?}");
        assert_eq!(frames[102], 1);
    }
}

/// B1011: the ramp's ease and clamps (SPEC.md): the smash row at a 16-tick swing, the half-speed row's two halves.
#[test]
fn ramps_ease_as_the_rows_say() {
    let p: Vec<u32> = (0..16).map(|k| ramp(120 / 16, 1, 16, (30.0, 7.0), k)).collect();
    assert_eq!(p, [6, 6, 6, 6, 6, 6, 4, 3, 1, 1, 1, 1, 1, 1, 1, 0]);
    assert_eq!(ramp(2, 2, 1, (1.0, 0.0), 0), 1);
    assert!((0..100).all(|k| ramp(2, 1, 100, (10.0, 0.0), k) == 1));
    let p: Vec<u32> = (0..16).map(|k| row_frames(&SHOT_HIT, 2, k)).collect();
    assert_eq!(p, [1, 2, 4, 5, 5, 5, 4, 4, 4, 3, 3, 2, 2, 2, 1, 1]);
}

/// B997: where each replay starts showing, from the original on slot 3 (□ on its first point; △ during that
/// replay's rally). □: the toss began in the game's tick 3 (our 4), the picture came back at tick 16. △: the serve
/// was recorded in the game's tick 66 (our 67), the picture came back at 52. Then a tick a vsync up to the marked
/// shot, slowed around it as in the game's own replay (B1025).
#[test]
fn replays_start_where_the_original_shows_them() {
    let drawn = |(from, slow): (i32, Slow)| (from - 1, slow);
    assert_eq!(drawn(plan(Start::Toss, &[67, 120], Some(4), 2, Mark::Shot)), (16, SHOT));
    assert_eq!(drawn(plan(Start::Serve, &[67, 120], Some(4), 2, Mark::Shot)), (52, SHOT));
    assert_eq!(plan(Start::Highlight, &[196, 293, 316], Some(4), 2, Mark::Shot), (313, SHOT));
    // a rally of more than 21 shots: 20 of the game's ticks before its 21st shot from the end
    let long: Vec<i32> = (0..25).map(|k| 101 + 40 * k).collect();
    assert_eq!(drawn(plan(Start::Toss, &long, Some(4), 2, Mark::None)), (100 + 40 * 4 - 20, Slow::Full));
    // never drawn before tick 1
    assert_eq!(drawn(plan(Start::Serve, &[10], None, 0, Mark::None)), (1, Slow::Full));
}

/// B1025: a replay □ asked for slows around its winning shot as the game's own does, from the original
/// (context/b1025/orig_asked3.txt, slot 4: □ in the post-point of a rally won by a stroke whose hitter swung 6 ticks
/// before it, the shot in the game's tick 327): every tick a vsync from the serve on, then the swing held
/// 10, 10, 9, 8, 6, 4 vsyncs and the hit's ramp, full speed again 15 ticks after the shot. An asked replay of a point
/// with no marked shot (slot 3's ace, context/b1025/orig_asked2.txt) plays every tick a vsync.
#[test]
fn an_asked_replay_slows_its_winning_shot() {
    let shots = [160, 250, 327];
    let planned = plan(Start::Toss, &shots, Some(70), 6, Mark::Shot);
    assert_eq!(planned, (83, SHOT));
    let frames: Vec<u32> = (300..=345).map(|t| between(&shots, planned, 6, t) + 1).collect();
    let mut want = vec![1; 21];
    want.extend([10, 10, 9, 8, 6, 4, 2, 3, 5, 6, 6, 6, 5, 5, 5, 4, 4, 3, 3, 3, 2, 1, 1, 1, 1]);
    assert_eq!(frames, want);
    let ace = plan(Start::Toss, &[76], Some(4), 0, Mark::None);
    assert!((17..=110).all(|t| between(&[76], ace, 0, t) == 0));
}

/// A bot match through the app's frame loop, one frame a fixed tick: the match point's replay runs its unseen ticks
/// within a frame or two, then each tick takes `between` + 1 frames (±1 for the clock's rounding). Needs the ISO.
#[test]
fn a_replay_skips_then_slows_in_frames() {
    use super::instant_replay::tests::app;
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut app = app(false);
    app.add_plugins(plugin);
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    let mut frames: Vec<(i32, u32)> = vec![];
    for _ in 0..60 * 60 * 40 {
        app.update();
        let g = app.world().resource::<Game>();
        if !g.instant.replaying {
            // an ace's replay has no skip to pace: wait for a rally's
            if !frames.is_empty() && app.world().resource::<Pace>().last.len() >= 2 {
                break;
            }
            frames.clear();
            continue;
        }
        match frames.last_mut() {
            Some((t, n)) if *t == g.instant.ticks => *n += 1,
            _ => frames.push((g.instant.ticks, 1)),
        }
    }
    let shots = app.world().resource::<Pace>().last.clone();
    let pace = app.world().resource::<Pace>();
    let lead = pace.last_lead;
    eprintln!("shots {shots:?}, lead {lead}, frames {frames:?}");
    let planned = plan(Start::Highlight, &shots, None, lead, pace.last_mark);
    let from = planned.0;
    assert!(shots.len() >= 2 && from > 20, "no skip to pace");
    // the skip: every hidden tick in the first two frames
    let at = frames.iter().position(|f| f.0 >= from - 1).expect("never shown");
    assert!(frames[..at].len() < 3 && frames[at].0 == from - 1, "skip {:?}", &frames[..=at]);
    for &(t, n) in &frames[at + 1..frames.len() - 1] {
        let want = between(&shots, planned, lead, t) + 1;
        assert!(n.abs_diff(want) <= 1, "tick {t}: {n} frames, want {want}");
    }
    assert!(frames.iter().map(|f| f.1).sum::<u32>() > 100, "no slow motion");
}

impl super::snapshot::Wire for Pace {}

/// B997: a replay □ asks for shows from the point's serve set-up, as the original's does: the first frame drawn is
/// 12 ticks after the server began the toss (the original's 13: it counts the tick before running it), then every
/// tick at full speed up to the marked shot's lead-in (B1025: slowed from there as the game's own replay is), not just
/// before the point's last shot, slowed. Bot match through the app's frame loop, □ on the first point. Needs the ISO.
#[test]
fn an_asked_replay_starts_at_the_serve() {
    use super::instant_replay::tests::app;
    use super::{Pads, Phase};
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut app = app(false);
    app.add_plugins(plugin);
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    // the tick the server began the toss, outside the replay (a toss that falls is tossed again: the last one)
    let (mut toss, mut tossing, mut asked) = (None, false, false);
    let mut frames: Vec<(i32, Phase)> = vec![];
    for _ in 0..60 * 60 * 10 {
        app.update();
        let g = app.world().resource::<Game>();
        if g.instant.replaying {
            frames.push((g.instant.ticks, g.phase.clone()));
            if g.phase == Phase::Post {
                break;
            }
            continue;
        }
        let now = g.phase == Phase::Serve && g.serving.toss.is_some();
        if now && !tossing {
            toss = Some(g.instant.ticks);
        }
        tossing = now;
        if !asked && g.instant.shown != 0 {
            app.world_mut().resource_mut::<Pads>().slots[0].serve = true;
            asked = true;
        }
    }
    let toss = toss.expect("no toss");
    // the run-up's ticks go by unseen within a frame or two; the first frame drawn is its last tick
    let at = frames.iter().position(|f| f.0 >= toss + 12).expect("never shown");
    assert!(at < 3 && frames[at] == (toss + 12, Phase::Serve), "first shown {:?}, want tick {} of the serve", frames[at], toss + 12);
    // then every tick at full speed up to the marked shot's lead-in
    let p = app.world().resource::<Pace>();
    let slowed = match (p.from.1, p.replay.as_ref().and_then(|s| s.last())) {
        (Slow::Marked(m), Some(&shot)) if m != Mark::None => shot - lead_ticks(p.replay_lead),
        _ => i32::MAX,
    };
    let slow = frames[at..].windows(2).filter(|w| w[1].0 < slowed).find(|w| w[1].0 != w[0].0 + 1);
    assert!(slow.is_none(), "not one tick a frame: {slow:?}");
}

#[cfg(test)]
mod catch_up_tests;
