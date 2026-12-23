//! B1178: the game's own instant replay puts the match back to the point's serve and runs unseen and unheard to just
//! before the highlighted shot (`replay_pace`). Nothing of those skipped ticks may sound or show: not their shots,
//! bounces, voices and crowd (all played at once as the replay began), and for a set-winning point not the Set Point
//! banner its serve raised. Needs the ISO.

use super::super::*;
use crate::{Args, GameSpace};

/// A singles bot match of two one-game sets (every game won is a set, its last point a set point) on court 1, with
/// replays on, the replay pacing, the cut-aways, reactions, popups and the match's sounds played into a test mixer.
fn app(sound: &crate::audio::Sound) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.init_asset::<crate::gs::GsMaterial>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 1, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 2, games: 1, pads: None });
    app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
    app.insert_resource(crate::replay_choice::Choice { replays: crate::replay_choice::Replays::On, ..default() });
    app.init_resource::<tick_input::TickPads>();
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_plugins((cutaway::plugin, bodyhit::plugin, surprise::plugin, reaction_voices::plugin, match_stats::plugin, panel::plugin, super::plugin, npcs::plugin, foot_fx::plugin, weather::plugin, heard::plugin, replay_pace::plugin, replay_camera::plugin));
    app.add_systems(PostStartup, setup);
    app.add_systems(FixedUpdate, (remember, effects::tick, tick_input::systems(), control, simulate, start_effects, age_balloons, motions, character::tick, played_out, held_ball, play_sounds).chain());
    app.add_systems(FixedUpdate, emote::play_lines.after(play_sounds));
    let mut iso = hst_data::fixture::iso().unwrap();
    app.insert_resource(crate::audio::court_bank(&mut iso, 1));
    app.insert_resource(crate::audio::GalleryBank(crate::audio::gallery_bank(&mut iso, 1, 0).map(std::sync::Arc::new)));
    app.insert_resource(sound.clone());
    app.add_plugins(instant_replay::plugin);
    app.finish();
    app.cleanup();
    app.world_mut().run_schedule(Startup);
    app.world_mut().run_schedule(PostStartup);
    app
}

/// What a replay's unseen run-up did: the sounds played and the ticks the Set Point banner
/// would draw over the held picture, and whether its point won a set.
#[derive(Debug, Default)]
struct RunUp {
    set: bool,
    sounds: u64,
    banner: u32,
}

/// Each own replay's run-up of a two-set bot match, the replay forced at every point that allows one.
fn run_ups() -> Vec<RunUp> {
    let sound = crate::audio::Sound::test(&mut hst_data::fixture::iso().unwrap());
    let mut a = app(&sound);
    let (mut out, mut set, mut was, mut last) = (vec![], false, false, false);
    for _ in 0..60 * 60 * 8 {
        let before = sound.plays();
        a.world_mut().run_schedule(FixedUpdate);
        let played = sound.plays() - before;
        let w = a.world_mut();
        let skipping = w.resource::<replay_pace::Pace>().skipping(w.resource::<Game>());
        let banner = w.resource::<Game>().finish.point.is_some() && !super::shown_banners(w.resource::<Game>(), w.get_resource::<replay_pace::Pace>()).is_empty();
        let mut g = w.resource_mut::<Game>();
        if !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
            g.instant.decision.replay = true;
            set = g.post.as_ref().is_some_and(|p| p.event == Some(hst_sim::score::Event::Set));
        }
        let own = g.instant.replaying && g.instant.start == instant_replay::Start::Highlight;
        if own && !was {
            out.push(RunUp { set, ..default() });
        }
        was = own;
        // the replay's first ticks, and every tick it runs unseen
        if let Some(r) = out.last_mut().filter(|_| own && (skipping || g.instant.ticks <= 2)) {
            r.sounds += played;
            r.banner += u32::from(banner);
        }
        // the match point's replay played out
        if last && !g.instant.replaying {
            break;
        }
        last |= own && g.score.match_over;
    }
    out
}

/// B1178: every own replay, a set-winning point's too, starts quietly and cleanly: nothing of its unseen run-up is
/// heard, and no Set Point banner from the serve it starts at shows.
#[test]
fn a_set_winning_replay_starts_clean() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let runs = run_ups();
    eprintln!("{runs:?}");
    assert!(runs.iter().any(|r| r.set), "no set-winning point was replayed: {runs:?}");
    for r in &runs {
        assert_eq!((r.sounds, r.banner), (0, 0), "a replay's run-up (set won: {}) sounded or showed its serve: {r:?}", r.set);
    }
}
