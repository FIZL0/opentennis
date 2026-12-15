//! B1059: the finish banner ("Service Ace", "Return Ace", "Smash Ace", "Counter") around the game's own instant
//! replay: the original raises it once, in the replay, never in the live post-point before it
//! (research/journal/2026-12-09-b1051-own-replay-reactions/SPEC.md R1). Needs the ISO.

use super::super::*;
use crate::{Args, GameSpace};
use std::time::Duration;

#[derive(Resource, Default)]
struct Log {
    /// Force the game's own replay at each point that allows one, on the point's own tick (where the game decides).
    force: bool,
    /// Ticks the banner was up at a tick's end in a live post-point with the game's own replay coming.
    live_up: usize,
    /// Ticks of a live post-point with the game's own replay coming.
    coming: usize,
    /// Ticks the banner was up at a tick's end in a live post-point with no replay coming.
    plain_up: usize,
    /// Points whose banner rose during the game's own replay.
    replay_raised: usize,
    was_up: bool,
}

/// On the point's tick, as the game's own decision would: the replay is coming.
fn force(mut g: ResMut<Game>, log: Res<Log>) {
    let due = !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0;
    if log.force && due {
        g.instant.decision.replay = true;
    }
}

/// Bots never ace: each rally's last shot so far counts as a counter, so every point won outright from its 3rd shot
/// earns the "Counter" banner (in the replay too, which plays the same rally).
fn counter(mut g: ResMut<Game>) {
    if g.phase == Phase::Rally && g.shots >= 3 {
        g.finish.mark_counter();
    }
}

/// The banners' tick (`popups::tick_banners`).
fn tick(mut g: ResMut<Game>) {
    g.finish.tick();
}

/// End of the tick, after the replay's button check: what a frame drawn now would show.
fn watch(g: Res<Game>, mut log: ResMut<Log>) {
    let up = g.finish.banner_up();
    if g.instant.replaying {
        log.replay_raised += usize::from(up && !log.was_up && g.instant.start == super::Start::Highlight);
    } else if g.phase == Phase::Post && super::own_coming(&g) {
        log.coming += 1;
        log.live_up += usize::from(up);
    } else if g.phase == Phase::Post && up {
        log.plain_up += 1;
    }
    log.was_up = up;
}

/// A singles bot match on the frame loop, the game's own replays On.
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
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, counter, simulate, force, motions, character::tick, played_out, held_ball, tick, super::run, watch).chain());
    app.init_resource::<ReactionRoots>();
    app.add_systems(FixedUpdate, (react_first.after(remember).before(control), reaction_roots.after(control).before(simulate)));
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.update();
    app
}

fn run(force: bool) -> Log {
    let mut app = app(force);
    for _ in 0..60 * 60 * 6 {
        app.update();
        if app.world().resource::<Game>().score.match_over {
            break;
        }
    }
    app.world_mut().remove_resource::<Log>().unwrap()
}

#[test]
fn the_finish_banner_shows_only_in_the_own_replay() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let plain = run(false);
    let forced = run(true);
    eprintln!("plain: live {} ticks up; forced: {} ticks coming, live {} up, {} raised in the replay", plain.plain_up, forced.coming, forced.live_up, forced.replay_raised);
    assert!(forced.coming > 0, "the game's own replay was never coming live");
    assert!(plain.plain_up > 0, "no finish banner in the plain match: nothing to hold");
    assert!(forced.replay_raised > 0, "no finish banner rose in an own replay");
    assert_eq!(forced.live_up, 0, "the finish banner showed live with the game's own replay coming");
}
