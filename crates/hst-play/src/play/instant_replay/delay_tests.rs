//! B1035: how long after the point the game's own replay starts, against the original's (PCSX2 slot 5, a replay
//! forced at each point: research/journal/2026-12-09-b1029-replay-camera-choice).

use super::super::*;
use super::tests::app;

/// Match ticks from each point's end (the post-point's first tick) to its forced replay's first tick, for the first
/// `n` replays of a bot match that don't end the match.
fn delays(n: usize) -> Vec<i32> {
    let mut app = app(false);
    let (mut out, mut was_post, mut was_replaying, mut from, mut last, mut event, mut over) = (vec![], false, false, 0, 0, None, false);
    for _ in 0..60 * 60 * 20 {
        app.world_mut().run_schedule(FixedUpdate);
        let mut w = app.world_mut().resource_mut::<Game>();
        let post = w.phase == Phase::Post;
        if post && !was_post && !w.instant.replaying {
            from = w.instant.ticks;
            event = w.post.as_ref().and_then(|p| p.event);
            over = w.score.match_over;
        }
        // forced as the original was driven: the decision's replay at every point that allows one
        if post && !w.instant.replaying && w.instant.decision.allowed && w.instant.shown == 0 {
            w.instant.decision.replay = true;
        }
        let g = app.world().resource::<Game>();
        // the replay's first tick runs from the serve: the point's last tick was the one before
        if g.instant.replaying && !was_replaying && !over {
            out.push(last - from + 1);
            eprintln!("replay {}: {} ticks after the point, event {:?}", out.len(), last - from + 1, event);
        }
        (was_post, was_replaying, last) = (post, g.instant.replaying, g.instant.ticks);
        if out.len() >= n {
            break;
        }
    }
    out
}

/// The original's game-own replay (PCSX2 slot 5, a replay forced at each point) comes 37–38 vsyncs after the point's
/// end: the post-point's 32 ticks, then its last picture held about five vsyncs. Ours (a tick a frame) starts after the
/// post-point's 37th tick: the replay's first picture is the 38th since the point. Before B1035 it was the 31st.
#[test]
fn the_own_replay_starts_as_long_after_the_point_as_the_original() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let d = delays(6);
    assert_eq!(d.len(), 6, "{d:?}");
    // a point with a judge's call sprite (out) shows it before the board's pause: those come later, in both
    assert!(d.iter().all(|&t| t >= 37), "a replay came sooner than the original's: {d:?}");
    assert!(d.iter().filter(|&&t| t == 37).count() >= 4, "most points' replays not 37 ticks after them: {d:?}");
}
