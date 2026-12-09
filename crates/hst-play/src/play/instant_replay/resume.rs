//! B1028: the live match comes out of a replay as the replay found it. A replay plays its point again from the serve
//! and, when its pads are spent, should stand where the live match stood as it began. Should anything make it go
//! another way, the match must not go on from the replayed point (a won point or game taken away, the score wound
//! back): the live state kept at the replay's start goes back, with only what a replay changes on purpose taken from
//! its end (the replay's counts and flags, `rand()` run on (B989), the lens flare it draws, the court's carts, the
//! camera it showed, and the presentation's own state: the replay cameras, the pacing, the cut-away director, the footstep debris, the sounds'
//! tick count).

use super::{Game, Recorder, snapshot};
use bevy::prelude::*;
use std::sync::Arc;

/// At a replay's start, before the serve's state goes back: the live match, unless a replay is already playing (△
/// starting it over keeps the first start's).
pub(super) fn keep(w: &mut World) {
    if w.resource::<Recorder>().live.is_none() {
        let s = snapshot::save(w);
        w.resource_mut::<Recorder>().live = Some(Arc::new(s));
    }
}

/// The replay's pads are spent: the live match as the replay found it goes back. Returns whether the replay had
/// gone its own way (the state it left differed from the live one).
pub(super) fn put_back(w: &mut World) -> bool {
    let Some(live) = w.resource_mut::<Recorder>().live.take() else { return false };
    let replayed = match_hash(w);
    let g = w.resource::<Game>();
    let ours = (g.instant.clone(), g.rng.rand, g.rng.flare.clone(), g.cam, g.prev_view);
    let recorder = w.resource::<Recorder>().clone();
    let camera = w.get_resource::<super::super::replay_camera::ReplayCamera>().cloned();
    let pace = w.get_resource::<super::super::replay_pace::Pace>().cloned();
    let director = w.get_resource::<super::super::cutaway::Director>().cloned();
    let debris = w.get_resource::<super::super::foot_fx::FootFx>().cloned();
    let carts = super::super::carts::keep(w);
    let heard = super::heard_tick(w);
    snapshot::restore(w, &live);
    super::super::carts::put_back(w, carts);
    super::run_on_heard(w, heard);
    w.insert_resource(recorder);
    if let Some(c) = camera {
        w.insert_resource(c);
    }
    if let Some(p) = pace {
        w.insert_resource(p);
    }
    if let Some(d) = director {
        w.insert_resource(d);
    }
    if let Some(d) = debris {
        w.insert_resource(d);
    }
    let mut g = w.resource_mut::<Game>();
    (g.instant, g.rng.rand, g.rng.flare, g.cam, g.prev_view) = ours;
    let diverged = match_hash(w) != replayed;
    if diverged {
        bevy::log::warn!("instant replay: the replayed point went its own way; the match goes on as the live point left it");
    }
    diverged
}

/// The match's state hash without what a replay changes on purpose: its counts and flags, and `rand()`.
pub(super) fn match_hash(w: &mut World) -> u64 {
    let (instant, rand) = {
        let mut g = w.resource_mut::<Game>();
        let g = g.bypass_change_detection();
        (std::mem::take(&mut g.instant), std::mem::take(&mut g.rng.rand))
    };
    let h = snapshot::state_hash(w);
    let mut g = w.resource_mut::<Game>();
    let g = g.bypass_change_detection();
    (g.instant, g.rng.rand) = (instant, rand);
    h
}
