//! B1061: singles post-point reactions pick a team reaction as doubles do. The original (the `bots_singles` save
//! state, Carol v Lola, a plain point with no replay) draws once from the shared generator per player at the
//! reaction start and plays team motions (`TEAM` + 2 and + 3 there); a point that ends a game keeps its `_set`
//! motions and draws nothing. Needs the ISO.

use super::*;
use crate::{Args, GameSpace};
use hst_sim::motion::id;
use std::time::Duration;

/// One reaction start: the shared draws it made and each player's motion.
#[derive(Clone, Debug)]
struct Start {
    draws: usize,
    motions: Vec<i32>,
}

#[derive(Resource, Default)]
struct Log {
    before: usize,
    reacted: bool,
    starts: Vec<Start>,
}

fn index(g: &Game) -> usize {
    g.rng.shared.0.1
}

fn before(g: Res<Game>, mut log: ResMut<Log>) {
    log.before = index(&g);
    log.reacted = g.post.as_ref().is_some_and(|p| p.reacted);
}

/// After the reactions' first check (`react_first`), or a tick's `simulate` for a start it made.
fn after(g: Res<Game>, held: Res<ReactionRoots>, mut log: ResMut<Log>) {
    let reacted = g.post.as_ref().is_some_and(|p| p.reacted);
    if reacted && !log.reacted {
        let draws = (index(&g) + 624 - log.before) % 624;
        let motions = g.players.iter().enumerate().map(|(i, p)| held.0.get(i).copied().flatten().or(p.root).map_or(-1, |r| r.motion as i32)).collect();
        log.starts.push(Start { draws, motions });
    }
    log.reacted = reacted;
}

/// A bot-only singles match with no replays, its reaction starts over the first `points` points.
fn starts(points: usize) -> Vec<Start> {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
    app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
    app.insert_resource(crate::replay_choice::Choice { replays: crate::replay_choice::Replays::Off, ..default() });
    app.init_resource::<tick_input::TickPads>();
    app.init_resource::<Log>();
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.init_resource::<instant_replay::Recorder>();
    app.add_plugins((cutaway::plugin, replay_camera::plugin, replay_pace::plugin, reaction_voices::plugin));
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, instant_replay::run).chain());
    app.init_resource::<ReactionRoots>();
    app.add_systems(FixedUpdate, (react_first.after(remember).before(control), reaction_roots.after(control).before(simulate)));
    app.add_systems(FixedUpdate, (before.after(remember).before(react_first), after.after(react_first).before(control)));
    app.add_systems(FixedUpdate, after.after(simulate).before(motions));
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.update();
    for _ in 0..60 * 60 * 8 {
        app.update();
        if app.world().resource::<Log>().starts.len() >= points {
            break;
        }
    }
    app.world_mut().remove_resource::<Log>().unwrap().starts
}

/// A plain singles reaction start draws the team pick for each player whose reaction is `gu`/`di` (whether or
/// not the draw lands on a team motion), none for a `_set` reaction or a body hit's.
#[test]
fn singles_reactions_draw_a_team_pick() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let starts = starts(8);
    eprintln!("singles reaction starts: {starts:?}");
    assert!(starts.len() >= 8, "too few points: {starts:?}");
    let picked = |m: i32| m == id::WON || m == id::LOST || m >= id::TEAM;
    for s in &starts {
        assert_eq!(s.motions.len(), 2, "{s:?}");
        let want = s.motions.iter().filter(|&&m| picked(m)).count();
        assert_eq!(s.draws, want, "a singles reaction start drew other than one team pick per won/lost reaction: {s:?}");
    }
    assert!(starts.iter().any(|s| s.draws == 2), "no plain point among the starts: {starts:?}");
    assert!(starts.iter().flat_map(|s| &s.motions).any(|&m| m >= id::TEAM), "no team reaction in singles: {starts:?}");
}

/// The original's plain singles point draws nothing at reaction frame 5: its winner, on a team motion, voices nothing
/// and draws no roll for it (its loser stood ~20 m from the cut-away camera, out of close view).
#[test]
fn a_singles_winner_on_a_team_reaction_draws_no_voice_roll() {
    for k in 0..5 {
        let mut rolled = false;
        let rv = hst_sim::sound::reaction_voice(2, id::TEAM + k, false, false, || {
            rolled = true;
            0
        });
        assert!(rv.is_none() && !rolled, "team motion {k}: {rv:?}, rolled {rolled}");
    }
}
