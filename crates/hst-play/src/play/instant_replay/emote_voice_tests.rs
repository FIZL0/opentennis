//! B1143: a replay chosen with □ runs unseen and unheard from the point's serve to its toss (`replay_pace`), so an
//! emote a player made while waiting for that serve is skipped with it: its voice line isn't heard as the replay
//! starts. Needs the ISO.

use super::super::tick_input::{IDLE, Replay, TickPads};
use super::super::*;
use crate::{Args, GameSpace};
use hst_sim::replay::Pad;
use std::time::Duration;

/// A singles match, 2P human on a queue of pads (1P a bot that serves first), with replays on, the replay pacing
/// and the voice lines played into a test mixer.
fn app(pads: Vec<[Pad; 4]>, sound: &crate::audio::Sound) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
    app.insert_resource(Pads { seats: Some([false, true, false, false]), autoplay: false, ..default() });
    app.insert_resource(crate::replay_choice::Choice { replays: crate::replay_choice::Replays::On, ..default() });
    app.insert_resource(Replay(pads.into_iter().collect()));
    app.init_resource::<TickPads>();
    app.insert_resource(sound.clone());
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.init_resource::<super::Recorder>();
    app.add_plugins((heard::plugin, replay_pace::plugin));
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, super::run).chain());
    app.add_systems(FixedUpdate, emote::play_lines.after(held_ball).before(super::run));
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.update();
    for i in 0..2 {
        app.world_mut().spawn((Figure(i), character::Motion::default()));
    }
    app
}

/// B1143: 2P flicks the upset emote (down: the big loss) while waiting for 1P's serve and its line plays; □ after the
/// point replays it from the toss: no voice line plays from the replay's start till its rally.
#[test]
fn a_replay_chosen_after_an_emote_plays_no_emote_voice() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let sound = crate::audio::Sound::test(&mut hst_data::fixture::iso().unwrap());
    let at = 10;
    let mut pads = vec![[IDLE; 4]; 60 * 60];
    pads[at][1] = Pad { rx: 0x80, ry: 0xff, ..IDLE };
    let mut a = app(pads, &sound);
    let (mut emoted, mut asked, mut replay) = (false, false, None);
    for _ in 0..60 * 60 {
        let before = sound.plays();
        a.update();
        let played = sound.plays() - before;
        let w = a.world_mut();
        let mut g = w.resource_mut::<Game>();
        if !g.instant.replaying {
            emoted |= played > 0 && g.players[1].emote > 0;
        }
        // □ as the board's pause runs out
        if !asked && g.phase == Phase::Post && !g.instant.replaying && g.instant.shown != 0 && g.instant.decision.allowed {
            asked = true;
            (g.instant.pending, g.instant.start, g.instant.decision.replay) = (true, super::Start::Toss, false);
            continue;
        }
        if g.instant.replaying {
            let lines = replay.get_or_insert(0);
            *lines += played;
            if g.phase == Phase::Rally {
                break;
            }
        }
    }
    assert!(emoted, "2P's emote line never played live");
    let lines = replay.expect("the □ replay never started");
    assert_eq!(lines, 0, "the replay's start played {lines} voice lines: the emote skipped with the serve's wait");
}
