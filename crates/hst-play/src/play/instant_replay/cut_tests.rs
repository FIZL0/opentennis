//! B1052: an instant replay's start cuts every match sound, as the original's does: 5 ticks after the set-up of a
//! replay □ asked for, 15 after the game's own (PCSX2 slot 4, B1034's probe: the fast release and key-off of every
//! sounding voice, the sequences still to key on dropped). Needs the ISO.

use super::super::*;
use super::Start;
use crate::{Args, GameSpace};

/// A bot singles match through the app with a bare mixer, the game's own replays on.
fn app_of() -> (App, crate::audio::Sound) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
    app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
    app.insert_resource(crate::replay_choice::Choice { replays: crate::replay_choice::Replays::On, ..default() });
    app.init_resource::<tick_input::TickPads>();
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.init_resource::<super::Recorder>();
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, super::run).chain());
    let sound = crate::audio::Sound::bare();
    sound.begin_match();
    app.insert_resource(sound.clone());
    app.update();
    (app, sound)
}

/// The first replayable point's replay, started as `start` says (the game's own, or □ asked for it): whether a match
/// sound started in the post-point still sounds, per tick from the replay's set-up (index 0) on.
fn sounding(start: Start) -> Vec<bool> {
    let (mut app, sound) = app_of();
    let (mut crowd, mut out) = (None, vec![]);
    for _ in 0..60 * 60 * 6 {
        app.world_mut().run_schedule(FixedUpdate);
        let mut g = app.world_mut().resource_mut::<Game>();
        let post = g.phase == Phase::Post;
        let i = &mut g.instant;
        if crowd.is_none() && !i.replaying && post && i.decision.allowed && i.shown != 0 {
            match start {
                Start::Highlight => i.decision.replay = true,
                _ => (i.pending, i.decision.replay, i.start) = (true, false, start),
            }
            crowd = Some(sound.endless());
        } else if let Some(c) = crowd.filter(|_| i.replaying) {
            out.push(sound.playing(c));
            if out.len() > 30 {
                break;
            }
        }
    }
    out
}

/// B1052: the match's sounds play on into the replay's first ticks, then cut on its 5th (□) or 15th (own) tick.
#[test]
fn a_replay_start_cuts_every_match_sound() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    for (start, at) in [(Start::Toss, 5), (Start::Highlight, 15)] {
        let s = sounding(start);
        assert!(s.len() > at, "{start:?}: no replay ({} ticks)", s.len());
        let cut = s.iter().position(|&on| !on);
        assert_eq!(cut, Some(at), "{start:?}: the match's sounds cut at replay tick {cut:?}, the original's at {at}: {s:?}");
    }
}
