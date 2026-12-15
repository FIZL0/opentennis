//! The ball's draw as the original's: the ball model's scale, its shadow and its outline.
//!
//! - The ball model (`ball1.mdl`) at the ball object's scale (2.0), grown with view depth in the serve, the rally
//!   and after the point so it keeps a least size on screen (`hst_sim::shade::ball_scale`).
//! - The shadow (`ballshadow.mdl`, a soft black disc) on the ground under the ball (`shade::ground`; a ray miss off
//!   the court leaves it where it was), turned to face the camera and stretched towards it with distance
//!   (`ball_shadow`, `ball_shadow_stretch`), at 2.5 × the ball object's scale, alpha 0.7 × the ball's.
//! - The outline: a second `ballshadow.mdl` standing at the ball facing the camera (`ball_outline`), alpha 1 × the
//!   ball's, drawn only at ball alpha 1; the ball model in front of it covers its middle.
//!
//! B1073: split, each half sizes the ball and turns the shadow and the outline by its own camera; the second half
//! draws turned copies of their draws (`twin_view`), posed at its own size.
//!
//! Both discs are GS draws (fog, ABE, TEST 25) like the ball's. The ball's alpha only drops below 1 in practice
//! mode (its fade-out), which the app doesn't have, so it is 1 here.

use bevy::prelude::*;
use hst_sim::shade;

use super::{BallView, Game, Phase, draw};
use crate::gs::GsMaterial;

/// The ball object's scale in the game.
const BALL_SCALE: f32 = 2.0;
/// The shadow's scale over the ball object's, and its alpha.
const SHADOW_SCALE: f32 = 2.5;
const SHADOW_ALPHA: f32 = 0.7;
/// B972: sort offset (m nearer) of both discs' draws, so they go after all of the court's blended scenery, as the game
/// draws the ball after the court. A court mod's pieces all sort at the court's middle (its water 5 m nearer still):
/// a disc beyond that went first and the water, a fence or glass drawn over it hid the outline's soft edge, which
/// writes no Z. Far more than any ball's distance from the court's middle.
const AFTER_SCENERY: f32 = 1000.0;

/// The outline billboard.
#[derive(Component)]
struct Outline;

/// A disc's GS draw whose material alpha has been scaled by its draw alpha.
#[derive(Component)]
struct Faded;

pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, outline.after(super::setup)).add_systems(Update, (fade, place.after(draw)));
}

/// Spawn the outline as a copy of the shadow's parts; both go through the ball's GS swap (`shade::Ball`), which also
/// gives them the court's fog.
// ponytail: `shade::Ball` also looks up the sun-shade light scale for them; it only scales the lit colour of a black disc
fn outline(mut commands: Commands, views: Query<(Entity, &BallView, &ChildOf)>, children: Query<&Children>, parts: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>) {
    for (e, v, up) in &views {
        if !v.0 {
            continue;
        }
        commands.entity(e).insert(crate::shade::Ball);
        let o = commands.spawn((Outline, crate::shade::Ball, Transform::default(), Visibility::default(), ChildOf(up.parent()))).id();
        for c in children.iter_descendants(e) {
            if let Ok((mesh, m)) = parts.get(c) {
                commands.spawn((mesh.clone(), m.clone(), ChildOf(o), crate::twin_view::Billboard::TURNED));
            }
        }
    }
}

/// Scale each disc draw's material alpha by the shadow's or the outline's alpha, once it has its GS draws.
fn fade(
    mut commands: Commands,
    views: Query<(Entity, Option<&BallView>), Or<(With<BallView>, With<Outline>)>>,
    children: Query<&Children>,
    parts: Query<&MeshMaterial3d<GsMaterial>, Without<Faded>>,
    mut materials: ResMut<Assets<GsMaterial>>,
) {
    for (e, v) in &views {
        let alpha = match v {
            Some(BallView(true)) => SHADOW_ALPHA,
            Some(BallView(false)) => continue,
            None => 1.0,
        };
        for c in children.iter_descendants(e) {
            let Ok(h) = parts.get(c) else { continue };
            if let Some(mut m) = materials.get_mut(&h.0) {
                m.uniform.color.w *= alpha;
                m.order = AFTER_SCENERY;
                // TFX as `GsMaterial::for_batch` picks it: HIGHLIGHT2 only at colour alpha 0x80
                m.key.modulate |= (m.uniform.color.w * 128.0) as i32 != 0x80;
                commands.entity(c).insert(Faded);
            }
        }
    }
}

/// A split half's camera in game space (world is game's x, −y, −z): its eye, down axis, the ball's depth and its lens
/// as the game's 4:3 half-width.
fn halfs_eye(c: &Transform, fov: f32, pos: [f32; 4]) -> ([f32; 4], [f32; 4], f32, f32) {
    let game = |v: Vec3| Vec3::new(v.x, -v.y, -v.z);
    let eye = game(c.translation);
    let depth = (Vec3::new(pos[0], pos[1], pos[2]) - eye).dot(game(*c.forward()));
    (eye.extend(1.0).to_array(), game(*c.down()).extend(0.0).to_array(), depth, (fov / 2.0).tan() / super::SHOWN_ASPECT)
}

/// Scale the ball and place the shadow and the outline (game space, under the court root) for the drawn ball and camera.
fn place(
    g: Res<Game>,
    own: Option<Res<super::own_camera::OwnCam>>,
    time: Res<Time<Fixed>>,
    smooth: Option<Res<super::smooth::Smooth>>,
    world: Option<Res<crate::shade::Shade>>,
    mut balls: Query<(&BallView, &mut Transform, Option<&Children>), Without<Outline>>,
    draws: Query<&Transform, (With<Mesh3d>, Without<BallView>, Without<Outline>)>,
    mut outlines: Query<(&mut Transform, &Children), With<Outline>>,
    cam: Query<(&Transform, &Projection), (With<crate::Orbit>, Without<Outline>, Without<BallView>)>,
    mut second: crate::twin_view::Second,
    mut commands: Commands,
    unturned: Query<(), (With<Mesh3d>, Without<crate::twin_view::Billboard>, Without<crate::twin_view::TwinOf>)>,
) {
    let a = time.overstep_fraction();
    let mix = |x: [f32; 3], y: [f32; 3]| {
        let p = Vec3::from(x).lerp(Vec3::from(y), a);
        [p.x, p.y, p.z, 1.0]
    };
    let (v0, view) = super::own_camera::shown(&g, own.as_deref());
    // B735: the drawn ball, a rollback's correction gliding out
    let off = smooth.map_or([0.0; 3], |s| s.ball.to_array());
    let (pos, eye) = (mix(g.prev_ball, g.flight.ball.pos), mix(v0.eye, view.eye));
    let pos = [pos[0] + off[0], pos[1] + off[1], pos[2] + off[2], 1.0];
    let [dx, dy, dz] = view.rot[1];
    // split, each half's ball size and disc go by its own camera (from the other end the shared camera's disc shows
    // its back, culled; and a half's widened lens shows the ball smaller)
    let split = second.eye().copied().zip(second.projection().map(|p| p.fov));
    let main = match (split, cam.single()) {
        (Some(_), Ok((c, Projection::Perspective(p)))) => halfs_eye(c, p.fov, pos),
        _ => (eye, [dx, dy, dz, 0.0], view.local([pos[0], pos[1], pos[2]])[2], view.fov.tan()),
    };
    let other = split.map(|(c, fov)| halfs_eye(&c, fov, pos));
    // B1073: each half's ball at its own size (the second half draws turned copies of the ball's draws, scaled)
    let grow = !matches!(g.phase, Phase::ChangeEnds(_));
    let size = |(_, _, depth, t): ([f32; 4], [f32; 4], f32, f32)| shade::ball_scale(BALL_SCALE, depth, t, grow);
    let ball = size(main);
    let disc = |(eye, down, depth, t): ([f32; 4], [f32; 4], f32, f32), ball: f32| {
        let (outline, m) = shade::ball_outline(ball, depth, t, pos, eye, down);
        let [x, y, z, p] = m.map(Vec4::from);
        Mat4::from_cols(x * outline, y * outline, z * outline, p)
    };
    let main_eye = main.0;
    let main = disc(main, ball);
    let twin = other.map(|o| main.inverse() * disc(o, size(o)));
    for (mut tr, parts) in &mut outlines {
        *tr = Transform::from_matrix(main);
        if let Some(m) = twin {
            for &c in parts {
                // the GS swap's later draws (the soft edge, the ring that shows round the ball) are turned too
                if unturned.contains(c) {
                    commands.entity(c).insert(crate::twin_view::Billboard::TURNED);
                }
                second.pose(c, Transform::from_matrix(m));
            }
        }
    }
    // the drawn court's collision world (the sun-shade's), else the match's
    let court = world.as_ref().map_or(&g.world.0, |s| &s.world);
    let ground = shade::ground(&court.court, &court.models, pos);
    // turned to and stretched towards the eye of the picture it's drawn in
    let shadow_from = |eye: [f32; 4]| {
        ground.map(|(point, normal)| {
            let [x, y, z, t] = shade::ball_shadow(point, normal, eye).map(Vec4::from);
            let s = BALL_SCALE * SHADOW_SCALE;
            Mat4::from_cols(x * s, y * s, z * s * shade::ball_shadow_stretch(t.to_array(), eye), t)
        })
    };
    let shadow = shadow_from(main_eye);
    for (v, mut tr, parts) in &mut balls {
        // the second half's copies, in this entity's space
        let twin = match (v.0, other) {
            (false, Some(o)) => Some(Mat4::from_scale(Vec3::splat(size(o) / ball))),
            (true, Some(o)) => shadow.zip(shadow_from(o.0)).map(|(m, t)| m.inverse() * t),
            _ => None,
        };
        match (v.0, shadow) {
            (false, _) => tr.scale = Vec3::splat(ball),
            (true, Some(m)) => *tr = Transform::from_matrix(m),
            (true, None) => {}
        }
        let Some(twin) = twin else { continue };
        for &c in parts.into_iter().flatten() {
            let Ok(t) = draws.get(c) else { continue };
            if unturned.contains(c) {
                commands.entity(c).insert(crate::twin_view::Billboard::TURNED);
            }
            second.pose(c, Transform::from_matrix(twin * t.to_matrix()));
        }
    }
}


#[cfg(test)]
mod tests {
    use super::super::*;
    use super::{BALL_SCALE, halfs_eye, shade};
    use crate::twin_view::{SecondEye, TwinOf};

    /// B1073: split, each half draws the ball at the size its own camera gives it (as the full screen does from that
    /// eye): the near half's ball isn't grown to the far half's size, and the far half's copy is (skipped without the ISO).
    #[test]
    fn each_half_sizes_the_ball_by_its_own_camera() {
        use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<SkinnedMeshInverseBindposes>().init_asset::<crate::gs::GsMaterial>();
        app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 4, pads: None });
        app.insert_resource(Pads { slots: default(), connected: 0, seats: Some([true, true, false, false]), autoplay: false });
        app.init_resource::<tick_input::TickPads>().init_resource::<ButtonInput<KeyCode>>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, setup);
        app.update();
        app.add_plugins((crate::twin_view::plugin, super::plugin));
        // (the render plugins that give a mesh its visibility aren't here; the second view copies only visible draws)
        let w = app.world_mut();
        let bare: Vec<Entity> = w.query_filtered::<Entity, (With<Mesh3d>, Without<Visibility>)>().iter(w).collect();
        for e in bare {
            w.entity_mut(e).insert(Visibility::default());
        }
        let pos = [0.5, -1.2, 9.0];
        {
            let mut g = app.world_mut().resource_mut::<Game>();
            g.phase = Phase::Rally;
            (g.flight.ball.pos, g.prev_ball) = (pos, pos);
        }
        // world space is the game's x, −y, −z
        let ball = Vec3::new(pos[0], -pos[1], -pos[2]);
        let fov = 0.9;
        let near = Transform::from_translation(ball + Vec3::new(0.3, 1.0, 3.0)).looking_at(ball, Vec3::Y);
        let far = Transform::from_translation(ball + Vec3::new(-1.0, 4.0, -30.0)).looking_at(ball, Vec3::Y);
        let lens = PerspectiveProjection { fov, ..default() };
        app.world_mut().spawn((Orbit { focus: ball, radius: 3.0, yaw: 0.0, pitch: 0.0 }, near, Projection::Perspective(lens.clone())));
        let second = app.world_mut().spawn_empty().id();
        app.insert_resource(SecondEye(Some((second, far, lens))));
        for _ in 0..3 {
            app.update();
        }
        let size = |c: &Transform| shade::ball_scale(BALL_SCALE, halfs_eye(c, fov, [pos[0], pos[1], pos[2], 1.0]).2, halfs_eye(c, fov, [pos[0], pos[1], pos[2], 1.0]).3, true);
        let (want_near, want_far) = (size(&near), size(&far));
        assert!(want_far > want_near * 1.5, "the far eye grows the ball ({want_near} → {want_far})");
        let w = app.world_mut();
        let (e, drawn) = w.query::<(Entity, &BallView, &Transform)>().iter(w).find(|(_, v, _)| !v.0).map(|(e, _, t)| (e, t.scale.x)).unwrap();
        assert_eq!(drawn, want_near, "the main half's ball");
        let draws: Vec<Entity> = w.query::<(Entity, &ChildOf)>().iter(w).filter(|(_, p)| p.parent() == e).map(|(c, _)| c).collect();
        let copies: Vec<f32> = w.query::<(&TwinOf, &Transform)>().iter(w).filter(|(t, _)| draws.contains(&t.0)).map(|(_, t)| t.scale.x * drawn).collect();
        assert!(!copies.is_empty(), "the second half has the ball's draws");
        for s in copies {
            assert!((s - want_far).abs() < 1e-4 * want_far, "the second half's ball: {s} vs {want_far}");
        }
        // the shadow turns to each half's eye: the near one at the ball's lower game z, the far one beyond it
        let (e, m) = w.query::<(Entity, &BallView, &Transform)>().iter(w).find(|(_, v, _)| v.0).map(|(e, _, t)| (e, t.to_matrix())).unwrap();
        let draws: Vec<Entity> = w.query::<(Entity, &ChildOf)>().iter(w).filter(|(_, p)| p.parent() == e).map(|(c, _)| c).collect();
        let turned: Vec<Mat4> = w.query::<(&TwinOf, &Transform)>().iter(w).filter(|(t, _)| draws.contains(&t.0)).map(|(_, t)| m * t.to_matrix()).collect();
        assert!(m.z_axis.z < 0.0, "the main half's shadow faces its eye");
        assert!(!turned.is_empty() && turned.iter().all(|t| t.z_axis.z > 0.0), "the second half's shadow faces its eye");
    }
}
