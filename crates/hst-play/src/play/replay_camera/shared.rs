//! B1028a: an instant replay re-runs its point, and the match reads the match camera (`Game::cam`): a human's stick
//! turns round when it looks from the +z end (`own_camera::flipped`), the walkers take its eye (`npcs`). The replay
//! camera and its cut-aways draw by writing that camera, so without this the replayed point read their views and
//! could go another way than the live one (the phone's reports: a human's runs mirrored by a shot from the other
//! end). While a replay runs, the match camera as the tick stepped it is kept here before they write it, and put
//! back at the next tick's start, after drawing's blend took what was shown.

use bevy::prelude::*;
use hst_sim::camera::Camera;

use super::super::Game;

/// The match camera a replayed tick left, before the replay camera drew over it: the replay's count and tick it
/// belongs to, so a replay started over (its serve's own camera put back) doesn't get it.
#[derive(Resource, Default)]
pub(in crate::play) struct MatchCam(Option<(i32, i32, Camera)>);

impl MatchCam {
    /// The match camera's eye this replayed tick, once the replay camera has drawn over `Game::cam`.
    pub(in crate::play) fn eye(&self) -> Option<[f32; 3]> {
        self.camera().map(|c| c.view.eye)
    }

    /// The match camera itself this replayed tick (from the end of the match's tick to the next one's start).
    pub(in crate::play) fn camera(&self) -> Option<Camera> {
        self.0.map(|(_, _, c)| c)
    }
}

/// After the match ticked (and stepped its camera), before the cut-aways and the replay camera write it.
pub(in crate::play) fn keep(g: Res<Game>, mut kept: ResMut<MatchCam>) {
    kept.0 = g.instant.replaying.then_some((g.instant.replays, g.instant.ticks, g.cam));
}

/// At the next tick's start, after `remember` took the drawn view to blend from: the match camera back.
pub(super) fn put_back(mut g: ResMut<Game>, mut kept: ResMut<MatchCam>) {
    let Some((replays, ticks, cam)) = kept.0.take() else { return };
    if g.instant.replaying && (g.instant.replays, g.instant.ticks) == (replays, ticks) {
        g.cam = cam;
    }
}
