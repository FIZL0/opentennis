//! B1063: the dissolve out of the court into the post-point close-up, on the app's frame loop (a bot match with the
//! cut-away director). Needs the ISO.

use super::super::*;
use super::Dissolve;
use super::replay_tests::{app, drawn};

/// Every cut into a post-point close-up fades out a still picture of the court: its last frame before the cut,
/// copied while the court showed in the post-point phase (not a live court drawn on under the shot, where the shown
/// player's reaction starts as it fades).
#[test]
fn the_dissolve_out_of_the_court_holds_its_last_frame() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut app = app();
    let (mut cuts, mut was_on, mut court_kept) = (0, false, false);
    for _ in 0..60 * 60 * 2 {
        app.update();
        let w = app.world_mut();
        let on = w.resource::<cutaway::Director>().on_screen();
        let d = w.resource::<Dissolve>();
        if on && !was_on && w.resource::<Game>().phase == Phase::Post && !w.resource::<Game>().instant.replaying {
            assert!(court_kept, "no frame of the court copied before the cut into the close-up");
            assert!(d.run.as_ref().is_some_and(|r| !r.to_court && r.k == 0), "the cut into the close-up doesn't fade the held court");
            cuts += 1;
        }
        was_on = on;
        // one frame as `draw` draws it: what the picture holds after it, while the court still shows
        drawn(&mut w.resource_mut::<Dissolve>());
        court_kept = !on && w.resource::<Dissolve>().kept;
        if cuts >= 3 {
            break;
        }
    }
    assert!(cuts >= 3, "only {cuts} cuts into a close-up");
}
