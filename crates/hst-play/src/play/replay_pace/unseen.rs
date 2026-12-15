//! B1159a: a replay's unseen ticks (its skip up to the first drawn tick, and a catch-up still owed: the rest of the
//! skip or a ✕/○ skip, `CatchUp`) never reach the screen. While they run over several frames the match's 3D cameras
//! stop drawing, so the picture holds the last frame drawn before them (the scene image keeps it, and the frame
//! persistence mixes towards it), and the replay's first frame shows its own start pose. Before, those frames drew
//! the fast-forward: players twitching at a replay's start, a stretch run fast after a skip.
//!
//! Each replay logs its pacing: where it is first drawn, how it slows, how many frames held the picture.
//!
//! Presentation only: nothing here writes the match, its random numbers or its timing.

use super::super::Game;
use super::{CatchUp, Pace};
use crate::hud_gamma::Scene;
use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Unseen>().add_systems(PostUpdate, hold.before(bevy::camera::CameraUpdateSystems)).add_systems(Last, tally);
}

/// The 3D cameras this module turned off, and the playing replay's frames so far: held, and drawn while unseen ticks
/// ran (0 unless a camera came on in the hold).
#[derive(Resource, Default)]
pub(super) struct Unseen {
    off: Vec<Entity>,
    held: u32,
    drawn: u32,
    /// The replay logged as planned (its count, `Instant::replays`).
    logged: i32,
}

/// The ticks run so far this frame are unseen ones: a planned replay before its first drawn tick, or a catch-up still
/// owed.
pub(super) fn unseen(g: &Game, p: &Pace, c: Option<&CatchUp>) -> bool {
    let skip = g.instant.replaying && p.first_drawn().is_some_and(|f| g.instant.ticks < f);
    skip || c.is_some_and(|c| c.owed > 0)
}

/// Each frame, before its cameras are read: while unseen ticks run the 3D cameras are off; after them, back on.
fn hold(g: Option<Res<Game>>, p: Res<Pace>, c: Option<Res<CatchUp>>, mut u: ResMut<Unseen>, mut cams: Query<(Entity, &mut Camera), With<Scene>>) {
    let Some(g) = g else { return };
    if g.instant.replaying && p.replay.is_some() && u.logged != g.instant.replays {
        u.logged = g.instant.replays;
        let (from, slow) = p.from;
        info!("replay pace {}: {:?} start, shots {:?}, first drawn tick {}, {slow:?}, now tick {}", g.instant.replays, g.instant.start, p.replay.as_deref().unwrap_or_default(), from - 1, g.instant.ticks);
    }
    let hide = unseen(&g, &p, c.as_deref());
    if hide {
        u.held += 1;
        for (e, mut cam) in &mut cams {
            if cam.is_active {
                cam.is_active = false;
                u.off.push(e);
            }
        }
        return;
    }
    if u.held > 0 {
        info!("replay pace {}: {} frames of unseen ticks, {} of them drawn", g.instant.replays, u.held, u.drawn);
        (u.held, u.drawn) = (0, 0);
    }
    for e in std::mem::take(&mut u.off) {
        if let Ok((_, mut cam)) = cams.get_mut(e) {
            cam.is_active = true;
        }
    }
}

/// End of each frame: a frame that ran unseen ticks with a 3D camera on drew them (the log's check).
fn tally(g: Option<Res<Game>>, p: Res<Pace>, c: Option<Res<CatchUp>>, mut u: ResMut<Unseen>, cams: Query<&Camera, With<Scene>>) {
    if g.is_some_and(|g| unseen(&g, &p, c.as_deref())) && cams.iter().any(|c| c.is_active) {
        u.drawn += 1;
    }
}

#[cfg(test)]
mod tests;
