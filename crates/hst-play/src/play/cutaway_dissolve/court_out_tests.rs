//! B1063: the dissolve out of the court into the post-point close-up, on the app's frame loop (a bot match with the
//! cut-away director). Needs the ISO.

use super::super::*;
use super::Dissolve;
use super::replay_tests::{app, drawn};

/// Every cut into a post-point close-up fades out a still picture of the court: its last frame before the shot was
/// picked, copied while the court showed in the post-point phase, before the players' reactions started (not a live
/// court drawn on under the shot, where the reaction plays as it fades), covering the screen from the pick.
#[test]
fn the_dissolve_out_of_the_court_holds_its_last_frame() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut app = app();
    let (mut cuts, mut was_picked, mut court_kept, mut copied_reacting) = (0, false, false, false);
    for _ in 0..60 * 60 * 2 {
        app.update();
        let w = app.world_mut();
        let picked = w.resource::<cutaway::Director>().showing();
        let g = w.resource::<Game>();
        let (post, replaying) = (g.phase == Phase::Post, g.instant.replaying);
        let reacted = g.post.as_ref().is_some_and(|p| p.reacted);
        let d = w.resource::<Dissolve>();
        if picked && !was_picked && post && !replaying {
            assert!(court_kept, "no frame of the court copied before the shot was picked");
            assert!(!copied_reacting, "the held court was copied after the reactions started");
            assert!(d.run.as_ref().is_some_and(|r| !r.to_court && r.k == 0), "the pick doesn't fade the held court");
            assert_eq!(d.court_share(0.99), 1.0, "the live court shows on the pick's tick");
            cuts += 1;
        }
        was_picked = picked;
        // one frame as `draw` draws it: what the picture holds after it, while the court still shows
        let copies = d.keep && !picked;
        drawn(&mut w.resource_mut::<Dissolve>());
        if copies {
            copied_reacting = reacted;
        }
        court_kept = !picked && w.resource::<Dissolve>().kept;
        if cuts >= 3 {
            break;
        }
    }
    assert!(cuts >= 3, "only {cuts} cuts into a close-up");
}
