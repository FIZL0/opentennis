//! B1036: a replay's post-point runs as long as the live one, so the voice lines it plays (the umpire's call, the
//! players' reactions) have the same time to finish before the next serve. Needs the ISO.
//!
//! The report (build 10f5ccf, before B1028/B1035) ended the replay 1.9 s after its cut-away: the lines still sounding
//! were cut by the next serve. Now the replay starts 7 ticks after the board's pause and the live match goes on from
//! there when its pads are spent (`replaying` stays set until the next serve), so the post-point is the live one's.

use super::super::*;
use crate::{Args, GameSpace};
use std::time::Duration;

/// A bot match on the frame loop, 60 Hz, with replay pacing, the cut-away director and the replay cameras.
fn app_of(chars: Vec<usize>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars, outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
    app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
    app.init_resource::<tick_input::TickPads>();
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.init_resource::<super::Recorder>();
    app.add_plugins((cutaway::plugin, replay_pace::plugin));
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, super::run).chain());
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.update();
    app
}

/// The frames the first point's post-point is on screen up to the next serve's set-up: with `replay`, the replayed
/// one's (the game's own replay forced), else the live one's.
fn first_post(chars: Vec<usize>, replay: bool) -> u32 {
    let mut app = app_of(chars);
    let mut frames = 0;
    for _ in 0..60 * 60 {
        app.update();
        let w = app.world_mut();
        let mut g = w.resource_mut::<Game>();
        if !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
            g.instant.decision.replay = replay;
        }
        let g = w.resource::<Game>();
        if g.phase == Phase::Post && g.instant.replaying == replay {
            frames += 1;
        } else if frames > 0 && g.phase == Phase::Serve && !g.instant.replaying {
            return frames;
        }
    }
    panic!("the first point's post-point didn't end");
}

/// B1036: the replayed post-point is on screen exactly as many frames as the same point's post-point without a
/// replay (its cut-away, the umpire's call and the reactions all get their full time), for two line-ups.
#[test]
fn a_replays_post_point_lasts_as_long_as_the_live_one() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    for chars in [vec![6, 1], vec![8, 0]] {
        let (live, replayed) = (first_post(chars.clone(), false), first_post(chars.clone(), true));
        eprintln!("{chars:?}: post-point {live} frames live, {replayed} in its replay");
        assert!(live > 60, "{chars:?}: a post-point of {live} frames");
        assert_eq!(replayed, live, "{chars:?}: the replay's post-point is cut short or drawn out");
    }
}
