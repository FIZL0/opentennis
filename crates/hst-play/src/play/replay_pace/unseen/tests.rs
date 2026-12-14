//! B1159a: through a bot match's replay on the app's frame loop, with every frame's catch-up budget spent at once (the
//! fewest catch-up ticks a frame, as a slow device runs them), no frame draws the replay's unseen ticks: the match
//! camera is off for each frame that ran them, and on again for the replay's first drawn tick. Needs the ISO.

use super::super::super::instant_replay::tests::app;
use super::super::super::{Game, Pads, Phase, kind};
use bevy::prelude::*;
use std::time::Duration;

/// A □ replay of the first point with ○ pressed in its rally, to the end of the replay: per frame, (replay tick, its
/// first drawn tick, unseen, camera on).
fn frames() -> Vec<(i32, Option<i32>, bool, bool)> {
    let mut app = app(false);
    app.add_plugins(super::super::plugin);
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.world_mut().resource_mut::<super::CatchUp>().budget = Some(Duration::ZERO);
    let cam = app.world_mut().spawn((Camera3d::default(), Camera::default(), crate::hud_gamma::Scene)).id();
    let (mut asked, mut skipped, mut out) = (false, false, vec![]);
    for _ in 0..60 * 60 * 10 {
        let was = app.world().resource::<Game>().instant.replaying;
        app.update();
        let w = app.world();
        let g = w.resource::<Game>();
        let p = w.resource::<super::Pace>();
        let on = w.get::<Camera>(cam).expect("camera").is_active;
        if g.instant.replaying || was {
            out.push((g.instant.ticks, p.first_drawn(), super::unseen(g, p, w.get_resource()), on));
        }
        if skipped && !g.instant.replaying {
            return out;
        }
        if !asked && g.instant.shown != 0 && !g.instant.replaying {
            app.world_mut().resource_mut::<Pads>().slots[0].serve = true;
            asked = true;
        } else if asked && !skipped && g.instant.replaying && g.phase == Phase::Rally {
            app.world_mut().resource_mut::<Pads>().slots[0].shot = Some(kind::SLICE);
            skipped = true;
        }
    }
    panic!("never got past the replay (asked {asked}, skipped {skipped})");
}

#[test]
fn replays_never_draw_their_unseen_ticks() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let f = frames();
    let held = f.iter().filter(|x| x.2).count();
    let drawn: Vec<_> = f.iter().filter(|x| x.2 && x.3).collect();
    eprintln!("{} replay frames, {held} ran unseen ticks, {} of them drawn", f.len(), drawn.len());
    assert!(held > 5, "the catch-up didn't spread over frames ({held})");
    assert!(drawn.is_empty(), "{} frames drew unseen ticks: {drawn:?}", drawn.len());
    // the first frame back on is the replay's first drawn tick
    let back = f.windows(2).find(|w| w[0].2 && !w[1].2).expect("never shown");
    assert_eq!(Some(back[1].0), back[1].1, "first frame shown {back:?}");
    assert!(back[1].3, "camera not back on");
}
