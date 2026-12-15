//! B1025a: the dissolve through an instant replay, on the app's frame loop (a bot match with the cut-away director and
//! an asked replay). Needs the ISO.

use super::super::*;
use super::Dissolve;
use crate::{Args, GameSpace};
use std::time::Duration;

/// A bot match on the frame loop, 60 Hz, with the cut-away director, the replay pacing and the dissolve.
pub(super) fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
    app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
    app.init_resource::<tick_input::TickPads>();
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.init_resource::<instant_replay::Recorder>();
    app.add_plugins((cutaway::plugin, replay_pace::plugin, super::plugin));
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, instant_replay::run).chain());
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.update();
    app
}

/// One frame as `draw` sees it with a screen: the copying pass draws when it is on (the post-point phase).
pub(super) fn drawn(d: &mut Dissolve) {
    if d.keep && !d.kept {
        d.copy_drawn();
    }
}

/// A replay asked for while the live point's cut-away is on screen, its frames copied: at the replay's end the cut back
/// to the court must not hold the picture from before the replay (the replay's own shot copied nothing; on the phone
/// that picture showed black).
#[test]
fn the_cut_back_after_a_replay_holds_no_frame_from_before_it() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut app = app();
    let (mut asked, mut copied_in_replay, mut checked, mut held) = (false, false, 0, false);
    let mut was_replaying = false;
    for _ in 0..60 * 60 * 3 {
        app.update();
        let w = app.world_mut();
        drawn(&mut w.resource_mut::<Dissolve>());
        let g = w.resource::<Game>();
        let replaying = g.instant.replaying;
        let on = w.resource::<cutaway::Director>().on_screen();
        // ask once the live shot's frames are copied (a frame drew the pass)
        if !asked && !replaying && on && w.resource::<Dissolve>().kept && instant_replay::askable(g, Some(&hst_base::replay_choice::Choice::default()), false) {
            asked = true;
            w.resource_mut::<Pads>().slots[0].serve = true;
        }
        let d = w.resource::<Dissolve>();
        if replaying && d.keep {
            copied_in_replay = true;
        }
        if was_replaying && !replaying {
            checked += 1;
        }
        if asked && !replaying && let Some(r) = &d.run
            && r.to_court
        {
            assert!(copied_in_replay, "the cut back after the replay holds the picture copied before it");
            held = true;
        }
        if checked > 0 && !replaying && w.resource::<Game>().phase == Phase::Rally {
            break;
        }
        was_replaying = replaying;
    }
    assert!(asked, "no replay asked during a cut-away");
    assert_eq!(checked, 1, "the replay didn't end");
    assert!(held, "the cut back after the replay didn't hold the replay's own last frame");
}

/// The same on the dissolve's state alone: a frame kept before the replay is dropped at its serve, and the replay's own
/// shot is copied and its frame held at the cut back.
#[test]
fn a_replay_drops_the_frame_kept_before_it() {
    let tick = |d: &mut Dissolve, on: bool, post: bool, serve: bool, replaying: bool| {
        let (was, was_post) = d.begin(on, post);
        let was_picked = std::mem::replace(&mut d.was_picked, on);
        if replaying {
            d.run = None;
            d.replay_tick(on, post);
        } else {
            d.cut(on && !was_picked, on, was, was_post, post, serve);
        }
        drawn(d);
    };
    // the replay's post-point shot is copied: its frame is held at the cut back
    let mut d = Dissolve { was_on: true, was_post: true, keep: true, kept: true, ..default() };
    tick(&mut d, false, false, true, true);
    assert!(!d.kept, "the frame copied before the replay is still kept");
    tick(&mut d, true, true, false, true);
    assert!(d.keep && d.kept, "the replay's shot isn't copied");
    tick(&mut d, true, false, true, false);
    assert!(d.run.as_ref().is_some_and(|r| r.to_court), "no held frame after the replay");
}
