//! B1142: the replay shots' roll on the picture. The match camera's rig (`super::super::camera`) rebuilds the view
//! from its pitch and yaw only, which drops the close-ups' tilt and the still shot's: the original's still shot opens
//! tilted by as much as 20° and levels out from there.

use bevy::prelude::*;
use hst_sim::camera::View;

use super::super::{Game, Orbit, own_camera};

/// While a replay shows, turns the drawn camera about its line of sight to the shown view's up (same eye, same
/// forward as the rig's).
pub(super) fn tilt(
    g: Option<Res<Game>>,
    own: Option<Res<own_camera::OwnCam>>,
    time: Res<Time<Fixed>>,
    mut q: Query<&mut Transform, With<Orbit>>,
) {
    let Some(g) = g.filter(|g| g.instant.replaying) else { return };
    let Ok(mut tf) = q.single_mut() else { return };
    let (v0, v) = own_camera::shown(&g, own.as_deref());
    tf.rotation = turned(&v0, &v, time.overstep_fraction());
}

/// The rotation of a camera between views `v0` and `v` (`a` of the way), rolled as they are (game space → Bevy:
/// (x, −y, −z); a view's second row points down the picture).
fn turned(v0: &View, v: &View, a: f32) -> Quat {
    let mix = |x: [f32; 3], y: [f32; 3]| {
        let p = Vec3::from(x).lerp(Vec3::from(y), a);
        Vec3::new(p.x, -p.y, -p.z)
    };
    Transform::default().looking_to(mix(v0.rot[2], v.rot[2]), -mix(v0.rot[1], v.rot[1])).rotation
}

#[cfg(test)]
mod tests {
    use super::super::super::*;
    use super::super::ReplayCamera;
    use crate::{Args, GameSpace, Orbit};
    use std::time::Duration;

    /// The original's replay close-ups tilt in and its still shot opens tilted and levels out: whenever the shown
    /// replay view is rolled, the drawn camera's up is that view's up, not level (skipped without the ISO).
    #[test]
    fn the_picture_tilts_with_the_replay_shot() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
        app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
        app.init_resource::<tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.world_mut().spawn((Orbit { focus: Vec3::ZERO, radius: 40.0, yaw: 0.0, pitch: 0.0 }, Projection::default(), Transform::default()));
        app.add_systems(Startup, setup);
        app.init_resource::<instant_replay::Recorder>();
        app.add_plugins((cutaway::plugin, replay_pace::plugin));
        app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, instant_replay::run).chain());
        app.add_systems(Update, (camera, super::tilt).chain());
        app.insert_resource(Time::<Fixed>::from_hz(60.0));
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
        app.update();
        let (mut rolled, mut still) = (0, 0);
        for _ in 0..60 * 60 * 6 {
            app.update();
            let w = app.world_mut();
            let mut g = w.resource_mut::<Game>();
            if !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
                g.instant.decision.replay = true;
            }
            let g = w.resource::<Game>();
            let Some(n) = w.resource::<ReplayCamera>().shot.as_ref().filter(|_| g.instant.replaying).map(|s| s.number) else {
                continue;
            };
            // between the last two ticks' views, as the picture blends them
            let a = w.resource::<Time<Fixed>>().overstep_fraction();
            let row = |r: usize| Vec3::from(g.prev_view.rot[r]).lerp(Vec3::from(g.cam.view.rot[r]), a);
            let (down, ahead) = (row(1), row(2));
            let fwd = Vec3::new(ahead.x, -ahead.y, -ahead.z).normalize();
            // the blend's up, square to its forward
            let up = Vec3::new(-down.x, down.y, down.z).reject_from_normalized(fwd).normalize();
            let level = fwd.cross(Vec3::Y).normalize().cross(fwd).normalize();
            if up.angle_between(level) < 0.1 {
                continue;
            }
            let tf = *w.query_filtered::<&Transform, With<Orbit>>().single(w).unwrap();
            let (shown_up, shown_fwd) = (tf.rotation * Vec3::Y, tf.rotation * -Vec3::Z);
            assert!(shown_fwd.angle_between(fwd) < 1e-3, "shot {n:#x}: the picture looks along {shown_fwd} for {fwd}");
            assert!(shown_up.angle_between(up) < 1e-3, "shot {n:#x}: the picture's up {shown_up} for the view's {up} ({}° from level)", up.angle_between(level).to_degrees());
            rolled += 1;
            still += usize::from(n == hst_sim::cutaway::STILL);
        }
        eprintln!("{rolled} rolled replay frames, {still} on the still shot");
        assert!(still > 0, "no rolled still shot in the replays");
    }
}
