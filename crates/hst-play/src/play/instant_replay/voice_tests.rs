//! B1034: the players' reaction voices around the game's own instant replay. Needs the ISO.
//!
//! The original (PCSX2 slot 4, the replay forced as the point ends) runs no reactions in the live post-point while
//! its own replay is coming: the players react, and voice, once, in the replay's post-point, on the instant replay's
//! keys (singles: the cheer's key 0, the groan's key 2).

use super::super::*;
use crate::{Args, GameSpace};
use std::time::Duration;

/// Each reaction voice line pushed, with the game's own replay as it stood (`own_replay`: coming, playing).
#[derive(Resource, Default)]
struct Heard(Vec<(Option<bool>, hst_sim::sound::Play)>);

fn hear(mut g: ResMut<Game>, mut h: ResMut<Heard>) {
    let own = super::own_replay(&g, None, false);
    for l in std::mem::take(&mut g.lines) {
        if let emote::Line::Reaction(_, p) = l {
            h.0.push((own, p));
        }
    }
}

/// A singles bot match on the frame loop with the reaction voices, the cut-away director and the replay pacing.
fn app_of(chars: Vec<usize>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars, outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
    app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
    app.insert_resource(crate::replay_choice::Choice { replays: crate::replay_choice::Replays::On, ..default() });
    app.init_resource::<tick_input::TickPads>();
    app.init_resource::<Heard>();
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.init_resource::<super::Recorder>();
    app.add_plugins((cutaway::plugin, replay_camera::plugin, replay_pace::plugin, reaction_voices::plugin));
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, super::run).chain());
    app.add_systems(FixedUpdate, hear.after(reaction_voices::step).after(super::run));
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.update();
    app
}

/// The reaction voice lines of a match's first `points` points, the game's own replay forced at each when `replay`.
fn lines(chars: Vec<usize>, replay: bool, points: usize) -> Vec<(Option<bool>, hst_sim::sound::Play)> {
    let mut app = app_of(chars);
    let (mut seen, mut was_post) = (0, false);
    for _ in 0..60 * 60 * 6 {
        app.update();
        let w = app.world_mut();
        let mut g = w.resource_mut::<Game>();
        if replay && !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
            g.instant.decision.replay = true;
        }
        let post = g.phase == Phase::Post && !g.instant.replaying;
        if was_post && !post && g.phase == Phase::Serve && !g.instant.replaying {
            seen += 1;
            if seen == points {
                break;
            }
        }
        was_post = post || was_post && g.phase != Phase::Serve;
    }
    std::mem::take(&mut app.world_mut().resource_mut::<Heard>().0)
}

/// B1034: with the game's own replay coming, the live post-point voices nothing; the replay's post-point voices
/// on the replay's keys. Without a replay the same points voice live (so the check sees voices). A point the forcing
/// can't replay (the decision didn't allow one) voices live as usual.
#[test]
fn own_replay_voices_each_reaction_once_in_the_replay() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut replayed = 0;
    for chars in [vec![6, 1], vec![8, 0]] {
        let plain = lines(chars.clone(), false, 6);
        let forced = lines(chars.clone(), true, 6);
        eprintln!("{chars:?}: without replays {plain:?}\n  with {forced:?}");
        assert!(plain.iter().any(|l| l.0.is_none()), "{chars:?}: no reaction voice in 6 points without replays");
        let live: Vec<_> = forced.iter().filter(|l| l.0 == Some(false)).collect();
        assert!(live.is_empty(), "{chars:?}: voiced live with the game's own replay coming: {live:?}");
        let in_replay: Vec<_> = forced.iter().filter(|l| l.0 == Some(true)).collect();
        replayed += in_replay.len();
        for (_, p) in in_replay {
            let replay_key = match p.program {
                7 => p.key == 0,
                8 => p.key >= 2,
                _ => true,
            };
            assert!(replay_key, "{chars:?}: a replay's reaction voice off the instant replay's keys: {p:?}");
        }
    }
    assert!(replayed > 0, "no replay voiced a reaction");
}

