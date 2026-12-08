//! The instant replay's pacing: the game's own replay skips (runs unseen and unheard) to just before the point's
//! highlighted shot, the last (B996), then slows the match down around it, each tick followed by in-between frames
//! the draws interpolate (`Time<Fixed>::overstep_fraction`), and plays the rest at full speed. One a button asked
//! for skips only to the serve's toss and plays at full speed (`plan`, B997). Only the clock changes: the
//! ticks the replay runs are the same, so the match and its generators are where they would be without it.
//!
//! The game's director (seen on slot 5's match point, research/journal/2026-10-12-p0b4d-instant-replay/4-PACE-FINAL)
//! ramps its slow-motion block across ticks: from ×a to ×b over n ticks, tick k shows
//! int(lo + (hi − lo)·(k/n)^curve) in-between frames, lo/hi = a − 1, b − 1 plus 0.999999 on the upper end (both
//! ends when slowing down).

use super::Game;
use super::instant_replay::Start;
use bevy::prelude::*;
use std::time::Duration;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Pace>()
        .add_systems(FixedUpdate, (log.after(super::simulate), hush.before(super::play_sounds), pace.after(super::instant_replay::run)));
}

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
    /// B997: the playing replay's first shown tick, and whether it slows down at its highlighted shot.
    #[serde(default)]
    from: (i32, bool),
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
}

/// The highlighted shot's slow-motion ramps, from its tick: (first tick, from ×, to ×, ticks, curve). The lead-in
/// is the director's default for a shot just ahead (its 62-frame budget over the ticks left, eased by t²: `LEAD_IN`
/// over the hitter's swing, B996; this row's 2 ticks when there is no swing), the shot's own the 2 → 6 → 1 pair; the
/// cut 15 ticks after the shot ends it.
// ponytail: the director picks a row per recorded shot's type (9 rows in the game program); this is the row the
// one recorded match point used (a rally shot), so smashes and specials pace like it — port the row pick to vary it
const RAMPS: [(i32, i32, i32, i32, f32); 3] = [(-2, 31, 1, 2, 2.0), (0, 2, 6, 3, 1.0), (3, 6, 1, 13, 1.0)];
const CUT: i32 = 15;
/// B996: the lead-in's frame budget, spread over the ticks from the hitter's swing (where the close-up cuts in) to the
/// shot: ×(62 / ticks) down to ×1. Seen on the original: 31, 24 frames over a 2-tick swing, 15, 15, 12, 8 over 4.
const LEAD_IN: i32 = 62;

/// B996: the ticks the highlighted shot's lead-in runs: the hitter's swing (the close-up's pick, `replay_camera`),
/// else the default row's 2.
fn lead_ticks(lead: i32) -> i32 {
    if lead > 0 { lead } else { RAMPS[0].3 }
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

/// B997: the replay's shown tick (the first drawn is the one before it, the run-up's last) and whether it slows
/// down, by what started it (the original's replay start). The game's own replay shows its highlighted shot
/// (`shown`), slowed. A replay a button asked for has no highlighted shot and plays at full speed: with □ it is first
/// drawn 12 ticks after the toss began, with △ (again, or over) 15 before the serve, and a rally of more than 21
/// shots 21 before its 21st shot from the end (the original's 13, 14 and 20: it counts a tick before the tick runs,
/// we after). Never drawn before tick 1.
fn plan(start: Start, shots: &[i32], toss: Option<i32>, lead: i32) -> (i32, bool) {
    if start == Start::Highlight {
        return (shown(shots, lead), true);
    }
    let from = if shots.len() > 21 {
        shots[shots.len() - 21] - 20
    } else if start == Start::Toss {
        toss.map_or(0, |t| t + 13)
    } else {
        shots.first().map_or(0, |serve| serve - 14)
    };
    (from.max(2), false)
}

/// The in-between frames after replay tick `tick` (0 none), the highlighted shot's hitter swinging `lead` ticks
/// before it.
fn between(shots: &[i32], lead: i32, tick: i32) -> u32 {
    let Some(&shot) = shots.last() else { return 0 };
    let k = tick - shot;
    if k >= CUT {
        return 0;
    }
    let n = lead_ticks(lead);
    let mut ramps = RAMPS;
    ramps[0] = (-n, LEAD_IN / n, 1, n, ramps[0].4);
    let Some(&(at, a, b, n, curve)) = ramps.iter().rev().find(|r| k >= r.0) else { return 0 };
    if k - at >= n {
        return 0;
    }
    let (a, b) = ((a - 1) as f32, (b - 1) as f32);
    let (lo, hi) = if a < b { (a, b + 0.999999) } else { (a + 0.999999, b + 0.999999) };
    (lo + (hi - lo) * hst_sim::musl::powf((k - at) as f32 / n as f32, curve)) as u32
}

impl Pace {
    /// The point's shots become the last point's (a replay of it starting before the next point files them); a
    /// replay starting, or starting over, is planned afresh (B997).
    pub(super) fn file(&mut self) {
        self.replay = None;
        if !self.shots.is_empty() {
            self.last = std::mem::take(&mut self.shots);
            self.last_toss = self.toss.take();
            self.last_lead = std::mem::take(&mut self.lead);
        }
    }
}

/// Each shot leaving the racket (the rally's count going up), outside a replay; the count's reset files the point.
fn log(g: Res<Game>, mut p: ResMut<Pace>) {
    if g.instant.replaying {
        return;
    }
    if (g.shots as usize) < p.shots.len() {
        p.last = std::mem::take(&mut p.shots);
        p.last_toss = p.toss.take();
        p.last_lead = std::mem::take(&mut p.lead);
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
    }
}

/// While the replay skips, nothing is heard.
// ponytail: drops the tick's queued sounds, crowd and umpire words; the ball's whistle stops on its own
fn hush(mut g: ResMut<Game>, p: Res<Pace>) {
    if p.replay.is_some() && g.instant.replaying && g.instant.ticks < p.from.0 {
        g.sounds.clear();
        g.cheers.clear();
        g.umpire.voice = None;
    }
}

/// End of each tick: the next tick's clock. Skipping, the fixed loop runs on within the frame; slowed, the next tick
/// comes after its in-between frames.
pub(super) fn pace(g: Res<Game>, mut p: ResMut<Pace>, mut virt: ResMut<Time<Virtual>>, mut fixed: ResMut<Time<Fixed>>) {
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
        p.from = plan(g.instant.start, &p.last, p.last_toss, p.last_lead);
        p.replay_lead = p.last_lead;
    }
    let shots = p.replay.get_or_insert_with(|| p.last.clone());
    let (from, slow) = p.from;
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
    }
    let between = if slow { between(shots, p.replay_lead, tick) } else { 0 };
    virt.set_relative_speed(1.0 / (between + 1) as f32);
    clamp_real(&mut virt, Duration::from_millis(250));
}

/// A frame runs at most `real` of real time, at whatever speed the clock runs. Bevy 0.20 caps the sped-up or slowed
/// delta instead of the real one, so the cap scales with the speed (P143); at speed 1 it is plain `max_delta`.
pub(super) fn clamp_real(virt: &mut Time<Virtual>, real: Duration) {
    virt.set_max_delta(real.mul_f64(virt.relative_speed_f64()));
}

/// The skip, then the slow motion observed on slot 5's match point (the original's ticks there: shown from 313,
/// shot 316; frames per tick from its slow-motion block). Its records were 196, 293, 316 and the point's end at 360.
#[test]
fn the_match_point_paces_as_the_original() {
    let shots = [196, 293, 316];
    assert_eq!(shown(&shots, 2), 313);
    let frames: Vec<u32> = (313..=332).map(|t| between(&shots, 2, t) + 1).collect();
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
    let frames: Vec<u32> = (733..=752).map(|t| between(&shots, 4, t) + 1).collect();
    assert_eq!(frames, [15, 15, 12, 8, 2, 3, 5, 6, 6, 6, 5, 5, 5, 4, 4, 3, 3, 3, 2, 1]);
}

/// B997: where each replay starts showing, from the original on slot 3 (□ on its first point; △ during that
/// replay's rally). □: the toss began in the game's tick 3 (our 4), the picture came back at tick 16. △: the serve
/// was recorded in the game's tick 66 (our 67), the picture came back at 52. Then a tick a vsync, no slow motion. The
/// game's own replay keeps the highlighted shot and its slow motion.
#[test]
fn replays_start_where_the_original_shows_them() {
    let drawn = |(from, slow): (i32, bool)| (from - 1, slow);
    assert_eq!(drawn(plan(Start::Toss, &[67, 120], Some(4), 2)), (16, false));
    assert_eq!(drawn(plan(Start::Serve, &[67, 120], Some(4), 2)), (52, false));
    assert_eq!(plan(Start::Highlight, &[196, 293, 316], Some(4), 2), (313, true));
    // a rally of more than 21 shots: 20 of the game's ticks before its 21st shot from the end
    let long: Vec<i32> = (0..25).map(|k| 101 + 40 * k).collect();
    assert_eq!(drawn(plan(Start::Toss, &long, Some(4), 2)), (100 + 40 * 4 - 20, false));
    // never drawn before tick 1
    assert_eq!(drawn(plan(Start::Serve, &[10], None, 0)), (1, false));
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
    let lead = app.world().resource::<Pace>().last_lead;
    eprintln!("shots {shots:?}, lead {lead}, frames {frames:?}");
    let from = shown(&shots, lead);
    assert!(shots.len() >= 2 && from > 20, "no skip to pace");
    // the skip: every hidden tick in the first two frames
    let at = frames.iter().position(|f| f.0 >= from - 1).expect("never shown");
    assert!(frames[..at].len() < 3 && frames[at].0 == from - 1, "skip {:?}", &frames[..=at]);
    for &(t, n) in &frames[at + 1..frames.len() - 1] {
        let want = between(&shots, lead, t) + 1;
        assert!(n.abs_diff(want) <= 1, "tick {t}: {n} frames, want {want}");
    }
    assert!(frames.iter().map(|f| f.1).sum::<u32>() > 100, "no slow motion");
}

impl super::snapshot::Wire for Pace {}

/// B997: a replay □ asks for shows from the point's serve set-up, as the original's does: the first frame drawn is
/// 12 ticks after the server began the toss (the original's 13: it counts the tick before running it), then every
/// tick at full speed, not just before the point's last shot, slowed. Bot match through the app's frame
/// loop, □ on the first point. Needs the ISO.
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
    // then every tick at full speed: an asked replay has no slow motion
    let slow = frames[at..].windows(2).find(|w| w[1].0 != w[0].0 + 1);
    assert!(slow.is_none(), "not one tick a frame: {slow:?}");
}
