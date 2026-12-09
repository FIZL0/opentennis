//! B989: an instant replay doesn't rewind `rand()`. The original plays the point again from its serve with the C
//! library's generator running on: every replayed tick draws what it drew live (the lens flare's draws; the replay's
//! fast run through the point before its slow part is those ticks too), and the replay's debris (the blades its
//! bounces and dives throw) draws on top. So the points after a replay take their seeds from further on than
//! without it. The port's debris draws on its own copy of `rand()` (`FootFx::crand`, presentation only); what that
//! copy drew during a replay goes onto `rand()` as the replay ends (or starts over).

use super::{Game, Recorder};
use bevy::prelude::*;
use hst_sim::rng::Rand;

/// At a replay's start, before the serve's state goes back: this pass's debris draws so far go on (△ started it
/// over), and `rand()` as the match has it now, which the replay keeps.
pub(super) fn live(w: &mut World) -> Rand {
    settle(w);
    w.resource::<Game>().rng.rand
}

/// After the serve's state is back: `rand()` runs on from where the match had it; the debris' copy is noted, so its
/// draws during the replay can be added.
pub(super) fn run_on(w: &mut World, live: Rand) {
    w.resource_mut::<Game>().rng.rand = live;
    let from = debris_rand(w);
    w.resource_mut::<Recorder>().debris_from = from;
}

/// The replay's pass ends (its pads are spent, or △ starts it over): the draws its debris made go onto `rand()`.
pub(super) fn settle(w: &mut World) {
    let Some(from) = w.get_resource_mut::<Recorder>().and_then(|mut r| r.debris_from.take()) else { return };
    let Some(to) = debris_rand(w) else { return };
    let n = draws_between(from, to);
    let r = &mut w.resource_mut::<Game>().rng.rand;
    (0..n).for_each(|_| _ = r.next());
}

fn debris_rand(w: &mut World) -> Option<Rand> {
    w.get_resource_mut::<super::super::foot_fx::FootFx>().map(|mut f| *f.crand())
}

/// How many draws take `from` to `to` (0 when it isn't within reach: a replay's debris draws a few thousand at most,
/// so the search stays short).
fn draws_between(mut from: Rand, to: Rand) -> u64 {
    const REACH: u64 = 1 << 20;
    for n in 0..REACH {
        if from.0 == to.0 {
            return n;
        }
        from.next();
    }
    bevy::log::warn!("instant replay: the debris' rand() is out of reach");
    0
}

#[cfg(test)]
mod tests {
    use super::super::super::*;
    use super::super::{Recorder, tests::app};
    use super::draws_between;
    use hst_sim::rng::Rand;

    #[test]
    fn draws_between_counts_the_steps() {
        let mut r = Rand::default();
        (0..1234).for_each(|_| _ = r.next());
        assert_eq!(draws_between(Rand::default(), r), 1234);
        assert_eq!(draws_between(r, r), 0);
    }

    /// The match point replays with a `rand()` draw every tick (a stand-in for the lens flare's, which the headless
    /// app doesn't tick): `rand()` comes out of the replay one draw a replayed tick further on than the point left
    /// it, and the rest of the match as the point left it.
    #[test]
    fn rand_runs_on_through_a_replay() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = app(false);
        app.add_systems(FixedUpdate, (|mut g: ResMut<Game>| _ = g.rng.rand.next()).before(control));
        let mut replayed = None;
        for _ in 0..60 * 60 * 30 {
            app.world_mut().run_schedule(FixedUpdate);
            let r = app.world().resource::<Recorder>();
            if r.back.is_some() {
                replayed = Some(replayed.map_or(0, |n| n + 1));
            }
            if r.caught_up.is_some() {
                break;
            }
        }
        let r = app.world().resource::<Recorder>();
        let (Some(mut back), Some(now), Some(ticks)) = (r.back.clone(), r.caught_up.clone(), replayed) else { panic!("no replay ran") };
        assert!(ticks > 100, "the replay ran {ticks} ticks");
        assert_eq!(draws_between(back.rng.rand, now.rng.rand), ticks, "rand() after the replay vs the point's end ({ticks} ticks replayed)");
        (back.instant, back.rng.rand) = (now.instant.clone(), now.rng.rand);
        assert_eq!(format!("{back:?}"), format!("{now:?}"), "the replay left the match elsewhere");
    }
}
