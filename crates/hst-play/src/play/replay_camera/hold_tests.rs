//! B1029: which replay shot shows when, and for how long, through the app's frame loop. Needs the ISO.
//!
//! The original (PCSX2 slot 5, a replay forced at each point; research/journal/2026-12-09-b1029-replay-camera-choice):
//! every replay it draws ends on the closing shot after the point's last shot, any shot it draws stays on screen at
//! least about half a second, and a replay whose last shot won the point shows that shot's close-up first.

use super::super::*;
use super::ReplayCamera;
use crate::{Args, GameSpace};
use std::time::Duration;

/// A bot match of `chars` on the frame loop, 60 Hz, with replay pacing, the cut-away director and the replay cameras.
pub(super) fn app_of(chars: Vec<usize>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars, outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
    app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
    app.init_resource::<tick_input::TickPads>();
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.init_resource::<instant_replay::Recorder>();
    app.add_plugins((cutaway::plugin, replay_pace::plugin));
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, instant_replay::run).chain());
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.update();
    app
}

/// One replay as drawn: the point's shots, and each shot shown in turn with the frames it was on screen.
struct Drawn {
    shots: Vec<super::Rec>,
    shown: Vec<(u8, u32)>,
}

impl Drawn {
    /// The point's last shot won it (the replay camera marks it).
    fn won(&self) -> Option<&super::Rec> {
        self.shots.last().filter(|s| self.shots.len() >= 2 && matches!(s.kind, 3 | 6))
    }
}

/// The game's own replays of `frames` frames of a bot match of `chars`, forced at every point that allows one.
fn drawn(chars: Vec<usize>, frames: usize) -> Vec<Drawn> {
    let mut app = app_of(chars);
    let (mut out, mut was, mut whole) = (Vec::<Drawn>::new(), false, 0);
    for _ in 0..frames {
        app.update();
        let w = app.world_mut();
        let mut g = w.resource_mut::<Game>();
        if !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
            g.instant.decision.replay = true;
        }
        let g = w.resource::<Game>();
        let (replaying, over) = (g.instant.replaying, g.score.match_over && g.phase != Phase::Post);
        let rc = w.resource::<ReplayCamera>();
        if replaying && !was {
            out.push(Drawn { shots: rc.live.clone(), shown: vec![] });
        }
        if replaying && let Some(d) = out.last_mut() {
            let n = rc.shot.as_ref().map_or(0, |s| s.number);
            match d.shown.last_mut() {
                Some((m, f)) if *m == n => *f += 1,
                _ => d.shown.push((n, 1)),
            }
        }
        if !replaying && was {
            whole = out.len();
        }
        was = replaying;
        if over && !replaying {
            break;
        }
    }
    out.truncate(whole);
    out
}

/// The original's closing shots: the end lists' (after a marked shot), or the second of the fast-forwarded replay's
/// first-shot pairs (0x5b → 0x5c, 0x5d → 0x5e, 0x5f → 0x60: an unmarked replay ends on it).
fn closing(n: u8) -> bool {
    (0x53..=0x5a).contains(&n) && n != hst_sim::cutaway::STILL || matches!(n, 0x5c | 0x5e | 0x60)
}

/// B1029: no replay shot is on screen for under half a second (30 frames; an ace's first shot 24, B1159b) but the
/// replay's last, which the match going on cuts off; every replay ends on a closing shot (or the still shot's hand-over
/// into one), and a replay whose last shot won the point shows a shot of it before the close.
#[test]
fn replay_shots_hold_and_end_on_the_close() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut seen = [0; 2];
    for chars in [vec![6, 1], vec![3, 6]] {
        for (i, d) in drawn(chars.clone(), 60 * 60 * 3).iter().enumerate() {
            eprintln!("{chars:?} replay {}: won {:?} shown {:x?}", i + 1, d.won().map(|s| (s.ty, s.kind, s.tick)), d.shown);
            // the post-point cut-away takes the camera from the replay's (no shot) once the closing shot is over
            let shown = match d.shown.split_last() {
                Some((&(0, _), rest)) if !rest.is_empty() => rest,
                _ => &d.shown[..],
            };
            let (last, before) = shown.split_last().expect("nothing shown");
            for (k, &(n, f)) in before.iter().enumerate() {
                // B1159b: an ace's replay hands its opening shot over on the serve, 25 vsyncs in on the original
                let ace = k == 0 && d.shots.len() == 1 && matches!(n, 0x5b | 0x5d | 0x5f);
                let least = if ace { 24 } else { 30 };
                assert!(f >= least, "{chars:?} replay {}: shot {n:#x} on screen {f} frames, {:x?}", i + 1, d.shown);
            }
            assert!(closing(last.0), "{chars:?} replay {}: ends on {:#x}, not a closing shot: {:x?}", i + 1, last.0, d.shown);
            if d.won().is_some() {
                let close = before.iter().rev().find(|s| s.0 != hst_sim::cutaway::STILL).map(|s| s.0);
                assert!(close.is_some_and(|n| (0x26..=0x50).contains(&n)), "{chars:?} replay {}: no close-up of the winning shot: {:x?}", i + 1, d.shown);
                seen[0] += 1;
            } else {
                seen[1] += 1;
            }
        }
    }
    eprintln!("won by the last shot, not: {seen:?}");
    assert!(seen.iter().all(|&n| n > 0), "a kind of replay not seen: {seen:?}");
}
