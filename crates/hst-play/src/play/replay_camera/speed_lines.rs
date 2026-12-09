//! B1016: the instant replay's still shot opens on radial speed lines, as the original's does: from the hit, light
//! streaks fan out over the picture from the spot where the ball was struck, clear round the spot itself and full
//! strength from about half the picture's height out, for [`SHOWN`] seconds of drawn frames, then they go at once.
//! The spot stays where it is in the world, so the fan's middle drifts with the shot's turn to follow the ball.
//!
//! One mesh of thin bands built once round the origin in the match camera's tangent space (x right, y up at
//! distance 1), moved and scaled each frame to the spot and the field of view, so it fans the same way at any aspect
//! ratio. Added onto the scene (encoded, as the GS adds).
//!
//! B1023: the original draws the fan after the court floor and the sky but under the props and players (a pillar
//! in front cuts the streaks off). On a disc court the fan is laid that way, on the floor's and the sky's own meshes
//! (`hst_base::speed_lines`, one pair of draws per mesh, kept on the mesh's place each frame); the mesh above is then
//! only the stand-in for a court with no floor and sky meshes known, where it lies over everything in the 3D picture.
//! The HUD stays on top. B1024: a mod court's are its draws' floor and sky parts (`hst_base::court_mod::SpeedLinesFloor`).
//!
//! Presentation only: nothing here writes the match, its random numbers or its timing.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Mesh, PrimitiveTopology};
use bevy::prelude::*;
use bevy::transform::TransformSystems;

use bevy::camera::visibility::VisibilitySystems;
use bevy::platform::collections::HashSet;
use hst_base::court_mod::SpeedLinesFloor;
use hst_base::gs::GsMaterial;
use hst_base::speed_lines::{self as court_draw, SpeedLinesMaterial};
use hst_base::weather::CourtLook;

use super::ReplayCamera;
use crate::Orbit;
use super::super::Game;

/// Seconds the lines stay on from the hit: the original's show for 18 drawn frames at 60 Hz.
const SHOWN: f32 = 18.0 / 60.0;
/// Bands round the full turn (the original's light streaks are about 1.6° apart).
const BANDS: u32 = 200;
/// The brightest band's added value (encoded 0..1): the original lifts the sky by about 36 of 255.
const PEAK: f32 = 0.15;
/// Distances from the spot, in half the picture's height: clear inside `CLEAR`, full strength from `FULL`, out to
/// `REACH` (past any corner wherever the spot is).
const CLEAR: f32 = 0.3;
const FULL: f32 = 1.0;
const REACH: f32 = 8.0;
/// How far in front of the camera the mesh is (m): just past its 0.1 m near plane.
const DEPTH: f32 = 0.11;

pub(super) fn plugin(app: &mut App) {
    // the court meshes' draws need the renderer (the headless tests have none)
    if app.is_plugin_added::<bevy::pbr::PbrPlugin>() && !app.is_plugin_added::<MaterialPlugin<SpeedLinesMaterial>>() {
        app.add_plugins(hst_base::speed_lines::plugin);
    }
    app.init_resource::<Fan>()
        .add_systems(PostUpdate, (draw, lay_on_court).chain().before(TransformSystems::Propagate).before(VisibilitySystems::VisibilityPropagate))
        .add_systems(PostUpdate, follow_court.after(TransformSystems::Propagate));
}

/// Where the fan's middle is while the lines show: in half the picture's height from its middle (x right, y up).
#[derive(Resource, Default)]
struct Fan(Option<Vec2>);

/// One of the two draws of a court floor or sky mesh (`hst_base::speed_lines`): the court part entity it copies.
#[derive(Component)]
struct OnCourt(Entity);

/// The court parts drawn again, and the two draws' materials (the alpha clear, the add).
#[derive(Default)]
struct Laid {
    parts: HashSet<Entity>,
    draws: Option<[Handle<SpeedLinesMaterial>; 2]>,
}

/// The lines as the court draws take them.
fn shape(centre: Vec2) -> court_draw::Lines {
    court_draw::Lines { centre: centre.extend(0.0).extend(0.0), shape: Vec4::new(BANDS as f32, PEAK, CLEAR, FULL) }
}

#[derive(Component)]
struct Lines;

/// The still shot's lines as they stand: the hit's spot (Bevy space) and the real time they came on.
#[derive(Default)]
struct Shown {
    spot: Option<(Vec3, f32)>,
}

/// Whether lines that came on `age` seconds ago still show.
fn showing(age: f32) -> bool {
    (0.0..SHOWN).contains(&age)
}

/// A small fixed random sequence (the bands' widths and strengths), apart from the match's own random numbers.
struct Lcg(u32);

impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
}

/// The fan round the origin, in tangent units of half the picture's height: each band a thin wedge, bright down its
/// middle and fading to nothing at its sides, from nothing at `CLEAR` to full at `FULL` and on out to `REACH`.
fn fan() -> Mesh {
    let mut rng = Lcg(0x5eed_1016);
    let (mut pos, mut col) = (Vec::new(), Vec::new());
    let cell = TAU / BANDS as f32;
    // across a band: nothing at its sides, full over its middle
    let across = [(-0.5, 0.0), (-0.2, 1.0), (0.2, 1.0), (0.5, 0.0)];
    for i in 0..BANDS {
        let width = cell * (0.5 + 0.3 * rng.next());
        let mid = cell * (i as f32 + 0.5) + (cell - width) * (rng.next() - 0.5);
        let c = PEAK * (0.55 + 0.45 * rng.next());
        let at = |a: f32, r: f32| Vec2::from_angle(a) * r;
        let rings = [(CLEAR, 0.0), (FULL, c), (REACH, c)];
        for w in rings.windows(2) {
            let [(r0, c0), (r1, c1)] = [w[0], w[1]];
            for s in across.windows(2) {
                let [(a0, k0), (a1, k1)] = [s[0], s[1]];
                let (e0, e1) = (mid + a0 * width, mid + a1 * width);
                let quad = [(at(e0, r0), c0 * k0), (at(e1, r0), c0 * k1), (at(e1, r1), c1 * k1), (at(e0, r1), c1 * k0)];
                for k in [0, 1, 2, 0, 2, 3] {
                    let (p, v) = quad[k];
                    pos.push([p.x * DEPTH, p.y * DEPTH, -DEPTH]);
                    col.push(enc(v));
                }
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
}

/// A grey as the scene's encoded value `v` (0..1) comes out of the patched PBR shader (`hud_gamma`).
fn enc(v: f32) -> [f32; 4] {
    let c = Color::srgb(v, v, v).to_linear();
    [c.red, c.green, c.blue, 1.0]
}

/// Where the spot falls on the picture, in tangent units (x right, y up), or `None` behind the camera.
fn on_picture(spot: Vec3, eye: &Transform) -> Option<Vec2> {
    let local = eye.rotation.inverse() * (spot - eye.translation);
    (local.z < -1e-3).then(|| Vec2::new(local.x, local.y) / -local.z)
}

/// Spawn the fan under the match camera once; each frame show it while the still shot's lines are on, at the hit's
/// spot.
#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    g: Option<Res<Game>>,
    rc: Option<Res<ReplayCamera>>,
    time: Res<Time<Real>>,
    cam: Query<(Entity, &Projection, &Transform), (With<Orbit>, Without<Lines>)>,
    mut lines: Query<(&mut Transform, &mut Visibility), With<Lines>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut shown: Local<Shown>,
    mut spawned: Local<bool>,
    mut middle: ResMut<Fan>,
    on_court: Query<(), With<OnCourt>>,
) {
    let Ok((camera, Projection::Perspective(p), eye)) = cam.single() else { return };
    if !*spawned {
        *spawned = true;
        let m = materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Add,
            fog_enabled: false,
            cull_mode: None,
            double_sided: true,
            ..default()
        });
        let e = commands
            .spawn((Lines, Mesh3d(meshes.add(fan())), MeshMaterial3d(m), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster, NotShadowReceiver))
            .id();
        commands.entity(camera).add_child(e);
        return;
    }
    let now = time.elapsed_secs();
    let still = rc.is_some_and(|rc| rc.still_on());
    match (&shown.spot, still, &g) {
        // the still shot just came on: the ball is at the hit
        (None, true, Some(g)) => {
            let [x, y, z] = g.flight.ball.pos;
            shown.spot = Some((Vec3::new(x, -y, -z), now));
        }
        (Some(_), false, _) => shown.spot = None,
        _ => {}
    }
    let at = shown.spot.filter(|&(_, t0)| showing(now - t0)).and_then(|(spot, _)| on_picture(spot, eye));
    let half = (p.fov * 0.5).tan();
    middle.0 = at.map(|c| c / half);
    // on the court's own floor and sky when it has them
    let at = at.filter(|_| on_court.is_empty());
    for (mut tf, mut vis) in &mut lines {
        let Some(c) = at else {
            *vis = Visibility::Hidden;
            continue;
        };
        *tf = Transform::from_translation(Vec3::new(c.x * DEPTH, c.y * DEPTH, 0.0)).with_scale(Vec3::new(half, half, 1.0));
        *vis = Visibility::Inherited;
    }
}

/// Draw every court floor and sky mesh (the hole, the sky, `_clo`, `_acc`, `_bg`; a mod court's floor and sky parts)
/// again with the fan while it shows:
/// the pairs are made when the court comes (and for any part found later), follow the part's mesh and whether it's
/// shown, and go with it.
#[allow(clippy::type_complexity)]
fn lay_on_court(
    mut commands: Commands,
    fan: Res<Fan>,
    look: Option<Res<CourtLook>>,
    materials: Option<ResMut<Assets<SpeedLinesMaterial>>>,
    court: Query<(Entity, &Mesh3d, &MeshMaterial3d<GsMaterial>, &InheritedVisibility, Option<&SpeedLinesFloor>)>,
    mut copies: Query<(Entity, &OnCourt, &mut Mesh3d, &mut Visibility), Without<MeshMaterial3d<GsMaterial>>>,
    mut laid: Local<Laid>,
) {
    let Some(mut materials) = materials else { return };
    for (e, of, mut mesh, mut vis) in &mut copies {
        let Ok((_, part, _, shown, floor)) = court.get(of.0) else {
            laid.parts.remove(&of.0);
            commands.entity(e).despawn();
            continue;
        };
        let lies_on = floor.map_or(&part.0, |f| &f.0);
        if mesh.0 != *lies_on {
            mesh.0 = lies_on.clone();
        }
        vis.set_if_neq(if fan.0.is_some() && shown.get() { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some(look) = look else { return };
    let draws = laid.draws.get_or_insert_with(|| [false, true].map(|add| materials.add(SpeedLinesMaterial { lines: shape(Vec2::ZERO), add })));
    if let Some(c) = fan.0 {
        for h in draws.iter() {
            if materials.get(h).is_some_and(|m| m.lines != shape(c)) {
                materials.get_mut(h).unwrap().lines = shape(c);
            }
        }
    }
    if !look.is_changed() && fan.0.is_none() {
        return;
    }
    let draws = draws.clone();
    for (part, mesh, m, _, floor) in &court {
        let id = m.0.id();
        if laid.parts.contains(&part) || !(floor.is_some() || look.holes.contains(&id) || look.skies.contains(&id) || look.bg.contains(&id)) {
            continue;
        }
        let mesh = floor.map_or(&mesh.0, |f| &f.0);
        laid.parts.insert(part);
        for d in &draws {
            commands.spawn((OnCourt(part), Mesh3d(mesh.clone()), MeshMaterial3d(d.clone()), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
        }
    }
}

/// The court draws stand where their parts do (after the parts' places are worked out: a sky follows the eye).
fn follow_court(parts: Query<&GlobalTransform, Without<OnCourt>>, mut copies: Query<(&OnCourt, &mut GlobalTransform, &Visibility)>) {
    for (of, mut at, vis) in &mut copies {
        if let (Ok(part), Visibility::Inherited) = (parts.get(of.0), vis) {
            *at = *part;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_still_shots_lines_show_for_18_frames_from_the_hit() {
        let frame = 1.0 / 60.0;
        assert!(showing(0.0));
        assert!(showing(17.0 * frame));
        assert!(!showing(18.0 * frame + 1e-4));
        assert!(!showing(-frame));
    }

    #[test]
    fn the_fan_is_clear_round_the_spot_and_reaches_past_the_corners() {
        let m = fan();
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
        let r: Vec<f32> = pos.iter().map(|p| Vec2::new(p[0], p[1]).length() / DEPTH).collect();
        let (near, far) = r.iter().fold((f32::MAX, 0.0f32), |(a, b), &x| (a.min(x), b.max(x)));
        assert!((near - CLEAR).abs() < 1e-4, "{near}");
        // a 21:9 picture's corner, in half heights, from a spot at its far edge
        assert!(far > 2.0 * 21.0 / 9.0 + 1.0, "{far}");
        assert_eq!(pos.len() as u32, BANDS * 2 * 3 * 6);
    }

    #[test]
    fn the_spot_falls_where_the_camera_sees_it() {
        let eye = Transform::from_xyz(0.0, 1.0, 5.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
        assert!(on_picture(Vec3::new(0.0, 1.0, 0.0), &eye).unwrap().length() < 1e-5);
        let right = on_picture(Vec3::new(1.0, 1.0, 0.0), &eye).unwrap();
        assert!((right.x - 0.2).abs() < 1e-5 && right.y.abs() < 1e-5, "{right}");
        assert!(on_picture(Vec3::new(0.0, 1.0, 10.0), &eye).is_none());
    }
}
