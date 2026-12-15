//! B1028: the live match comes out of a replay as the replay found it. A replay plays its point again from the serve
//! and, when its pads are spent, should stand where the live match stood as it began. Should anything make it go
//! another way, the match must not go on from the replayed point (a won point or game taken away, the score wound
//! back): the live state kept at the replay's start goes back, with only what a replay changes on purpose taken from
//! its end (the replay's counts and flags, `rand()` run on (B989), the lens flare it draws, the court's carts, the
//! camera it showed, and the presentation's own state: the replay cameras, the pacing, the cut-away director, the footstep debris, the sounds'
//! tick count).
//!
//! B1051: after a point the game's own replay shows, the live post-point held back for the replay (no reactions, no
//! finish banner: `instant_replay::own_coming`), and the original goes on from the replay's post-point: the players
//! react once, in the replay, and the match keeps the replay's state from there. So does a replay □ asked for once
//! the live post-point had held its reactions back. A replay that ended the point another way (a different winner or
//! score) still gives the live match back, which then reacts.

use super::{Game, Recorder, snapshot};
use bevy::prelude::*;
use std::sync::Arc;

/// At a replay's start, before the serve's state goes back: the live match, unless a replay is already playing (△
/// starting it over keeps the first start's).
pub(super) fn keep(w: &mut World) {
    if w.resource::<Recorder>().live.is_none() {
        let s = snapshot::save(w);
        let g = w.resource::<Game>();
        let held = from_replay(g).then(|| outcome(g));
        let mut r = w.resource_mut::<Recorder>();
        (r.live, r.held) = (Some(Arc::new(s)), held);
    }
}

/// B1051: the match goes on from the replay about to start, not from the live post-point: it is the game's own, or
/// the live post-point has held its reactions back for it.
pub(super) fn from_replay(g: &Game) -> bool {
    super::own_coming(g) || held(g)
}

/// B1051: the live post-point is holding its reactions back: it would have sent them by now (the scoreboard's pause
/// is over) but hasn't.
pub(super) fn held(g: &Game) -> bool {
    let Some(p) = g.post.as_ref().filter(|p| g.phase == super::Phase::Post && p.event.is_some() && !p.reacted && !p.calling_match) else { return false };
    let (mut next, mut score, mut rally) = (p.clone(), g.score.clone(), g.rally);
    next.step_with(&mut score, &mut rally, &g.board, false, false);
    next.reacted
}

/// B1051: what the point came to: the score, its winner and what it did to the score.
fn outcome(g: &Game) -> String {
    format!("{:?} {} {:?}", g.score, g.post_winner, g.post.as_ref().map(|p| p.event))
}

/// The replay's pads are spent: the live match as the replay found it goes back. Returns whether the replay had
/// gone its own way (the state it left differed from the live one).
pub(super) fn put_back(w: &mut World) -> bool {
    let Some(live) = w.resource_mut::<Recorder>().live.take() else { return false };
    if let Some(left) = w.resource_mut::<Recorder>().held.take() {
        if outcome(w.resource::<Game>()) == left {
            return false;
        }
        bevy::log::warn!("instant replay: the game's own replay ended its point another way; the live post-point goes on");
        // ponytail: that live post-point then reacts late, with the replay still marked as playing
    }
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
