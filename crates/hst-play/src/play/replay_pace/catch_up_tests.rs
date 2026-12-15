//! B1101: a replay's unseen run-up and a ✕/○ skip run their ticks over as many frames as the catch-up budget needs,
//! not all in one frame. Bot match through the app's frame loop, □ on the first point, ○ in its replay's rally. Needs
//! the ISO.

use super::super::instant_replay::tests::app;
use super::super::{Game, Pads, Phase, kind};
use bevy::prelude::*;
use std::time::Duration;

/// Fixed ticks run since the counter was last read.
#[derive(Resource, Default)]
struct Ran(u32);

fn count(mut r: ResMut<Ran>) {
    r.0 += 1;
}

/// The asked replay of the first point, ○ pressed in its rally, to the next live serve: the most ticks one frame ran
/// while the replay played or caught up, the first tick each frame showed, and the score there.
fn replay_frames(setup: impl FnOnce(&mut App)) -> (u32, Vec<i32>, String) {
    let mut app = app(false);
    app.add_plugins(super::plugin);
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.init_resource::<Ran>().add_systems(FixedUpdate, count);
    setup(&mut app);
    let (mut asked, mut skipped, mut most, mut seen) = (false, false, 0, vec![]);
    for _ in 0..60 * 60 * 10 {
        app.world_mut().resource_mut::<Ran>().0 = 0;
        let was = app.world().resource::<Game>().instant.replaying;
        app.update();
        let ran = app.world().resource::<Ran>().0;
        let g = app.world().resource::<Game>();
        if g.instant.replaying || was {
            most = most.max(ran);
            seen.push(g.instant.ticks);
        }
        if skipped && !g.instant.replaying && g.phase == Phase::Serve {
            return (most, seen, format!("{:?}", g.score));
        }
        if !asked && g.instant.shown != 0 && !g.instant.replaying {
            app.world_mut().resource_mut::<Pads>().slots[0].serve = true;
            asked = true;
        } else if !skipped && g.instant.replaying && g.phase == Phase::Rally {
            app.world_mut().resource_mut::<Pads>().slots[0].shot = Some(kind::SLICE);
            skipped = true;
        }
    }
    panic!("never got past the replay (asked {asked}, skipped {skipped})");
}

/// Budget spent at once: each frame runs the fewest catch-up ticks, and the replay and the match after it are the same
/// as when the whole catch-up runs in one frame (the frames before the fix: 278 ticks in one).
#[test]
fn a_spent_budget_spreads_the_catch_up() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let budget = |b: Duration| move |app: &mut App| app.world_mut().resource_mut::<super::CatchUp>().budget = Some(b);
    let (most, seen, score) = replay_frames(budget(Duration::ZERO));
    let (whole, seen_whole, score_whole) = replay_frames(budget(Duration::MAX));
    eprintln!("most ticks in one replay frame: {most} over {} frames (unlimited budget: {whole} over {} frames)", seen.len(), seen_whole.len());
    assert!(most <= super::CATCH_UP_MIN, "a replay frame ran {most} ticks at once");
    assert!(whole > 100, "the unlimited budget didn't catch up in one frame ({whole})");
    assert!(seen.len() > seen_whole.len(), "no frames added");
    assert_eq!(score, score_whole, "the match after the replay isn't the same");
}
