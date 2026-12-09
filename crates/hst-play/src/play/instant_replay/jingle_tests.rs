//! B1064: the game/set-won jingle (and the match-end one) of a point the game's own replay shows: cued once, as the
//! replay ends, never at the live verdict before it nor under the replay. Without a replay its timing is the
//! verdict's, as before. Needs the ISO.

use super::super::*;
use crate::{Args, GameSpace};
use std::time::Duration;

#[derive(Resource, Default)]
struct Log {
    /// Force the game's own replay at each point that allows one, on the point's own tick (where the game decides).
    force: bool,
    tick: u32,
    /// The tick the last replay's pads ran out.
    replay_end: Option<u32>,
    was_playing: bool,
    /// Jingles cued with the game's own replay coming, or while a replay plays.
    early: Vec<(u8, bool)>,
    /// Jingles cued right as a replay ended (within a tick).
    after: usize,
    /// Jingles cued elsewhere (no replay around): the verdict's own timing.
    plain: usize,
}

/// On the point's tick, as the game's own decision would: the replay is coming.
fn force(mut g: ResMut<Game>, log: Res<Log>) {
    let due = !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0;
    if log.force && due {
        g.instant.decision.replay = true;
    }
}

/// After the sim (where the BGM's director takes the cue, `play_sounds`): the jingle cued, and where.
fn take(mut g: ResMut<Game>, r: Res<super::Recorder>, mut log: ResMut<Log>) {
    log.tick += 1;
    let playing = r.outside.is_some();
    if log.was_playing && !playing {
        log.replay_end = Some(log.tick - 1);
    }
    log.was_playing = playing;
    let Some(key) = g.jingle.take() else { return };
    if key == 0 {
        return;
    }
    if super::own_coming(&g) || playing {
        log.early.push((key, playing));
    } else if log.replay_end.is_some_and(|e| log.tick - e <= 1) {
        log.after += 1;
    } else {
        log.plain += 1;
    }
}

fn app(forced: bool) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
    app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
    app.insert_resource(crate::replay_choice::Choice { replays: crate::replay_choice::Replays::On, ..default() });
    app.init_resource::<tick_input::TickPads>();
    app.insert_resource(Log { force: forced, ..default() });
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.init_resource::<super::Recorder>();
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, force, super::hold_jingle, take, motions, character::tick, played_out, held_ball, super::run).chain());
    app.init_resource::<ReactionRoots>();
    app.add_systems(FixedUpdate, (react_first.after(remember).before(control), reaction_roots.after(control).before(simulate)));
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.update();
    app
}

/// Plays the match out, and a little past its last point so the match point's own replay can end.
fn run(force: bool) -> Log {
    let mut app = app(force);
    let mut over = 0;
    for _ in 0..60 * 60 * 8 {
        app.update();
        if app.world().resource::<Game>().score.match_over {
            over += 1;
            if over > 60 * 30 {
                break;
            }
        }
    }
    app.world_mut().remove_resource::<Log>().unwrap()
}

#[test]
fn the_won_jingle_waits_for_the_own_replay() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let plain = run(false);
    let forced = run(true);
    eprintln!("plain: {} at the verdict, {} after a replay, early {:?}", plain.plain, plain.after, plain.early);
    eprintln!("forced: {} at the verdict, {} after a replay, early {:?}", forced.plain, forced.after, forced.early);
    assert!(plain.plain >= 2, "no won-game jingles in the plain match");
    assert!(forced.early.is_empty(), "a won jingle played before or under the game's own replay: {:?}", forced.early);
    assert!(forced.after >= 2, "the won jingles didn't come as the replays ended");
}
