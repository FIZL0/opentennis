//! B1028: a replay re-runs exactly the point it shows and leaves the live match as it was. A singles match whose 1P a
//! person drives (scripted pads: runs, shots, the serve) asks for every point's replay with □; each replayed tick's
//! state matches the live tick it replays, the replayed point ends with the live point's winner, and the match comes
//! out of the replay with the score and the state the point left.

use super::super::*;
use super::Recorder;
use crate::{Args, GameSpace};
use std::collections::HashMap;

/// A singles match of `games` games, 1P a person (fed through `Pads` as the devices would), 2P a bot, with the sim
/// systems the point-over waits on (sounds, body hits, the court's figures).
fn app(games: i32, court: usize) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    let iso = hst_data::fixture::ISO_PATH.into();
    app.insert_resource(Args { iso, archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court, stage: Some(court as u32), play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games, pads: None });
    app.insert_resource(Pads { seats: Some([true, false, false, false]), autoplay: false, ..default() });
    app.init_resource::<tick_input::TickPads>();
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.init_resource::<Recorder>();
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, super::run).chain());
    // B1028a: the replay camera (and the cut-aways it runs after) move g.cam as the app's do
    app.add_plugins((cutaway::plugin, replay_pace::plugin));
    app.update();
    let mut iso = hst_data::fixture::iso().unwrap();
    app.insert_resource(crate::audio::Sound::test(&mut iso));
    app.add_plugins(heard::plugin);
    app.add_systems(FixedUpdate, (flare_tick.after(remember).before(control), react_first.before(control), reaction_roots.after(control).before(simulate)));
    app.add_systems(FixedUpdate, (play_sounds.after(held_ball).before(super::run), bodyhit::pose.after(character::tick).before(played_out)));
    app.init_resource::<ReactionRoots>().init_resource::<bodyhit::Posed>().init_resource::<bodyhit::Bones>();
    npcs::sim_plugin(&mut app);
    bodyhit::sim_plugin(&mut app);
    app
}

/// The match state hash without what a replay changes on purpose: its own counts and flags (`instant`), `rand()`,
/// which runs on through it (B989), and the drawn camera (B1028a: the match camera under it counts, the blend doesn't).
fn hash(w: &mut bevy::prelude::World) -> u64 {
    let (instant, rand, cam, prev_view, cut) = {
        let mut g = w.resource_mut::<Game>();
        let blank = Camera::new();
        (std::mem::take(&mut g.instant), std::mem::take(&mut g.rng.rand), g.cam, std::mem::replace(&mut g.prev_view, blank.view), std::mem::take(&mut g.cam_cut))
    };
    // B1028a: the match camera the tick stepped is held to the live one's; the replay camera's view drawn over it isn't
    if let Some(kept) = w.get_resource::<replay_camera::shared::MatchCam>().and_then(|m| m.camera()) {
        w.resource_mut::<Game>().cam = kept;
    }
    let h = snapshot::state_hash(w);
    let mut g = w.resource_mut::<Game>();
    (g.instant, g.rng.rand, g.cam, g.prev_view, g.cam_cut) = (instant, rand, cam, prev_view, cut);
    h
}

/// A person's pads, the same for the same seed: a direction held for a while, now and then a shot.
struct Person(u32, u32);

impl Person {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12345);
        self.0 >> 16
    }

    fn press(&mut self, pad: &mut SlotPad) {
        if self.1 == 0 {
            const DIRS: [u16; 9] = [0, 0x10, 0x20, 0x40, 0x80, 0x30, 0x60, 0xc0, 0x90];
            pad.dpad = DIRS[self.next() as usize % DIRS.len()];
            self.1 = 5 + self.next() % 30;
        }
        self.1 -= 1;
        if self.next().is_multiple_of(12) {
            pad.shot = Some([0, 1, 3][self.next() as usize % 3]);
        }
    }
}

#[derive(Default)]
struct Point {
    /// The live point's state hash after each tick, by the replay's tick count.
    live: HashMap<i32, u64>,
    /// The score the live point left (points, games): who won it.
    won: Option<([i32; 2], [i32; 2])>,
}

/// Every point of a short match replayed on □: (replays, replayed ticks compared or replays that went another way, the
/// first mismatch). With `nudge` each replay's rally is knocked off course (its ball turned back), so it can go its
/// own way: it isn't held to the live point then, only the match after it is.
fn replay_every_point(seed: u32, nudge: bool, court: usize) -> (i32, usize, Option<String>) {
    let mut app = app(2, court);
    let mut person = Person(seed, 0);
    let (mut point, mut compared, mut asked) = (Point::default(), 0, false);
    let (mut replayed_winner, mut nudged, mut other_way) = (None, false, 0);
    for _ in 0..60 * 60 * 20 {
        let replaying = app.world().resource::<Game>().instant.replaying;
        if !replaying {
            let mut pads = app.world_mut().resource_mut::<Pads>();
            person.press(&mut pads.slots[0]);
        }
        let g = app.world().resource::<Game>();
        if nudge && !nudged && g.instant.replaying && g.phase == Phase::Rally && g.shots >= 1 {
            nudged = true;
            let mut g = app.world_mut().resource_mut::<Game>();
            let v = g.flight.ball.vel;
            g.flight.ball.vel = [-v[0], v[1], -v[2]];
        }
        app.world_mut().run_schedule(FixedUpdate);
        let w = app.world_mut();
        let h = hash(w);
        let g = w.resource::<Game>();
        let (i, phase, score) = (&g.instant, g.phase.clone(), g.score.clone());
        if g.score.match_over && !i.replaying && !i.pending {
            break;
        }
        // the point is scored: who won it shows in the score it left
        let scored = g.post.as_ref().is_some_and(|p| p.event.is_some());
        if i.replaying {
            if let Some(&live) = point.live.get(&i.ticks) {
                compared += 1;
                if live != h && !nudged {
                    return (i.replays, compared, Some(format!("replay {} tick {}: state differs from the live point's ({phase:?})", i.replays, i.ticks)));
                }
            }
            if replayed_winner.is_none() && scored {
                replayed_winner = Some((score.points, score.games));
            }
        } else {
            if i.ticks == 0 {
                // a new serve set-up (or the match's first): a new point
                (point, asked, replayed_winner) = (Point::default(), false, None);
            }
            point.live.insert(i.ticks, h);
            if point.won.is_none() && scored {
                point.won = Some((score.points, score.games));
            }
            // □ once the board has paused: the point's replay
            if !asked && i.shown != 0 && i.decision.allowed && phase == Phase::Post {
                asked = true;
                app.world_mut().resource_mut::<Pads>().slots[0].serve = true;
            }
        }
        // the replay's pads are spent: the point's winner and score as live, the match where the point left it
        let mut r = app.world_mut().resource_mut::<Recorder>();
        if let (Some(_), Some(_)) = (&r.back, &r.caught_up) {
            let (back, now) = (r.back.take().unwrap(), r.caught_up.take().unwrap());
            let replays = now.instant.replays;
            // out of the replay: the match as the live point left it, apart from what a replay changes on purpose
            let mut after = app.world().resource::<Game>().clone();
            (after.instant, after.rng.rand, after.rng.flare, after.cam, after.prev_view) = (back.instant.clone(), back.rng.rand, back.rng.flare.clone(), back.cam, back.prev_view);
            if format!("{after:?}") != format!("{back:?}") {
                let (a, b) = ((after.score.points, after.score.games), (back.score.points, back.score.games));
                return (replays, compared, Some(format!("replay {replays} (nudged {nudged}): the match went on elsewhere, score {a:?}, live {b:?}")));
            }
            if std::mem::take(&mut nudged) {
                other_way += usize::from(replayed_winner != point.won);
                continue;
            }
            if replayed_winner != point.won {
                return (replays, compared, Some(format!("replay {replays}: scored {replayed_winner:?}, live {:?}", point.won)));
            }
            if (back.score.points, back.score.games) != (now.score.points, now.score.games) {
                return (replays, compared, Some(format!("replay {replays} left the score {:?} {:?}, live {:?} {:?}", now.score.points, now.score.games, back.score.points, back.score.games)));
            }
        }
    }
    let replays = app.world().resource::<Game>().instant.replays;
    (replays, if nudge { other_way } else { compared }, None)
}

#[test]
fn a_replay_reruns_its_point_and_leaves_the_match_as_it_was() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let (replays, compared, bad) = replay_every_point(7, false, 0);
    eprintln!("{replays} replays, {compared} ticks compared");
    assert_eq!(bad, None);
    assert!(replays >= 3 && compared > 1000, "{replays} replays, {compared} ticks compared");
}

/// The phone's bug (B1028): a replayed point that goes another way than the live one (team 2 winning the point team
/// 1 won) mustn't carry on into the match: the score and the match state come out of the replay as the live point
/// left them.
#[test]
fn a_replay_that_goes_its_own_way_leaves_the_match_as_it_was() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let (replays, other_way, bad) = replay_every_point(7, true, 0);
    eprintln!("{replays} replays, {other_way} went another way");
    assert_eq!(bad, None);
    assert!(replays >= 3 && other_way >= 1, "{replays} replays, {other_way} went another way");
}


/// B1028a: the phone's court 4, whose walkers read the camera's eye: with the replay camera drawing over the match
/// camera, the replayed point still re-runs the live one tick for tick.
#[test]
fn a_replay_among_the_walkers_reruns_its_point() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let (replays, compared, bad) = replay_every_point(7, false, 4);
    eprintln!("{replays} replays, {compared} ticks compared");
    assert_eq!(bad, None);
    assert!(replays >= 3 && compared > 1000, "{replays} replays, {compared} ticks compared");
}
