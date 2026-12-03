//! B871: the players' own shadows on Shadows High and Original. The sun's shadow map covers the whole court, so a
//! player got a few texels of it and PCF blurred them into a soft blob. The PS2 draws each player's shadow from a
//! texture of its own: the player seen along the sun into a small picture, projected on the ground. Here the same:
//! each match player (with its racket and whatever it wears) is drawn by a camera of its own along the sun, an
//! orthographic view fitted each frame to the player's joints and rigid parts, into a 512² picture; the hole's
//! ground around the court is drawn again with that picture projected on it along the sun, multiplying the frame
//! buffer by 1 − darken × coverage (the hole's shadow strength S, weather included, as [`super::projected`]). Each
//! texel is in or out, one texel of bilinear filter between them: a hard edge. While these draw, the players leave
//! the sun's map; Shadows Low (the phones') keeps them in it and these cameras stay off.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::camera::{ImageRenderTarget, RenderTarget, ScalingMode};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::skinning::SkinnedMesh;
use bevy::mesh::{MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, DepthBiasState, RenderPipelineDescriptor,
    SpecializedMeshPipelineError, TextureFormat,
};
use bevy::shader::ShaderRef;
use hst_sim::shade;

use crate::graphics::{Graphics, Shadows};

/// A match player's figure root: it and everything under it get a [`players`](self) shadow of their own.
#[derive(Component)]
pub struct OwnShadow;

/// The picture's size in texels.
const SIZE: u32 = 512;
/// Around the joints and rigid parts' boxes, for the flesh, hair and clothes over them (metres).
const PAD: f32 = 0.3;
/// The light view's depth along the sun, centred on the player (metres).
const DEPTH: f32 = 8.0;
/// The render layers the player cameras see, one each (doubles: four players).
const LAYERS: [usize; 4] = [32, 33, 34, 35];
/// The hole's ground the shadows can fall on (game space, metres): the doubles court and well beyond, as far as a
/// player runs and its shadow reaches; 2.5 m above and below the court's level.
const GROUND: [f32; 3] = [16.0, 2.5, 24.0];
/// With the props' projected shadows: after the hole's draws and before everything standing on it.
const ORDER: f32 = -5.0e5;

/// The court's ground the player shadows are drawn on (a mesh in game space under the court root).
#[derive(Resource)]
struct Ground {
    root: Entity,
    mesh: Handle<Mesh>,
}

/// A figure's shadow camera, its picture, render layer and ground draw.
#[derive(Component)]
struct Lamp {
    cam: Entity,
    image: Handle<Image>,
    layer: usize,
    draw: Option<(Entity, Entity)>,
}

/// On a player camera: the figure it draws.
#[derive(Component)]
struct LampOf(Entity);

/// A mesh under an [`OwnShadow`] figure.
#[derive(Component)]
struct Body;

/// A [`Body`] mesh this module took out of the sun's map (and gives back at Low).
#[derive(Component)]
struct Lifted;

/// One player's shadow on the ground: its picture, where the picture lies (world → (u, v)) and the darkening (x).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct PlayerShadowMaterial {
    #[uniform(0)]
    pub darken: Vec4,
    #[texture(1)]
    pub texture: Handle<Image>,
    #[uniform(3)]
    pub uv_from_world: Mat4,
}

impl Material for PlayerShadowMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://hst_base/shadow/players.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://hst_base/shadow/players.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Multiply
    }

    fn depth_bias(&self) -> f32 {
        ORDER
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // as the props' projected shadows: either winding, pulled a little towards the eye, Cd × Cs, alpha kept
        descriptor.primitive.cull_mode = None;
        if let Some(ds) = descriptor.depth_stencil.as_mut() {
            ds.depth_write_enabled = Some(false);
            ds.bias = DepthBiasState { constant: 16, slope_scale: 1.0, clamp: 0.0 };
        }
        let blend = BlendState {
            color: BlendComponent { src_factor: BlendFactor::Dst, dst_factor: BlendFactor::Zero, operation: BlendOperation::Add },
            alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
        };
        for t in descriptor.fragment.iter_mut().flat_map(|f| f.targets.iter_mut().flatten()) {
            t.blend = Some(blend);
        }
        Ok(())
    }
}

pub fn plugin(app: &mut App) {
    bevy::asset::embedded_asset!(app, "players.wesl");
    app.add_plugins(MaterialPlugin::<PlayerShadowMaterial>::default())
        .add_systems(Update, (lamps, bodies.after(lamps), draws.after(lamps).after(crate::weather::apply), gone))
        .add_systems(
            PostUpdate,
            fit.after(bevy::transform::TransformSystems::Propagate).before(bevy::camera::visibility::VisibilitySystems::UpdateFrusta),
        );
}

/// Whether the players cast their own shadows: Shadows High and Original.
fn own(g: Option<&Graphics>) -> bool {
    g.is_some_and(|g| matches!(g.shadows_drawn(), Shadows::High | Shadows::Original))
}

/// B878: whether the ground the player shadows fall on is drawn: there is one and its court is shown. Under a court
/// mod the layout court is kept but hidden (`court_mod::DiscCourt`); the mod's own ground takes its place
/// ([`spawn_ground_tris`], B879), and one with none there keeps the players in the sun's map, as a court with no ground.
fn ground_drawn(ground: Option<&Ground>, shown: &Query<&InheritedVisibility>) -> bool {
    ground.is_some_and(|g| shown.get(g.root).is_ok_and(|v| v.get()))
}

/// The hole's ground around the court (game space): its receiver triangles inside [`GROUND`], the props' receiver
/// pass ([`shade::receiver_tris`]) with a box for the shadow volume. `None` when the hole has none there.
fn ground_mesh(hole: &hst_data::mdl::Model, mats: &hst_data::mtl::Mtl) -> Option<Mesh> {
    let [x, y, z] = GROUND;
    // inside where d + n·p > 0; rows are the planes' nx, ny, nz, d. The cap and the sun-facing plane always pass,
    // so no triangle is dropped for facing away from the sun.
    let planes: shade::Planes = [
        [[0.0, -1.0, 1.0, 0.0], [0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, -1.0], [1.0, x, x, z]],
        [[0.0, 0.0, 0.0, 0.0], [0.0, -1.0, 1.0, 0.0], [1.0, 0.0, 0.0, 0.0], [z, y, y, 1.0]],
    ];
    let tris = shade::receiver_tris(&planes, hole, mats);
    if tris.is_empty() {
        return None;
    }
    let pos: Vec<[f32; 3]> = tris.into_iter().flatten().collect();
    Some(Mesh::new(PrimitiveTopology::TriangleList, default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos))
}

/// Keep the court's ground for the player shadows (`root` the game-space court root).
pub fn spawn_ground(commands: &mut Commands, root: Entity, hole: &hst_data::mdl::Model, mats: &hst_data::mtl::Mtl) {
    let Some(mesh) = ground_mesh(hole, mats) else { return };
    commands.queue(move |world: &mut World| {
        let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
        world.insert_resource(Ground { root, mesh });
    });
}

/// B879: of a court mod's ground triangles (game space, up is −y), the ones the player shadows fall on: lying flat
/// enough (either winding) and reaching into [`GROUND`]. `None` when none do.
fn ground_mesh_of(tris: &[[Vec3; 3]]) -> Option<Mesh> {
    let reach = Vec3::from(GROUND);
    let pos: Vec<[f32; 3]> = tris
        .iter()
        .filter(|t| (t[1] - t[0]).cross(t[2] - t[0]).try_normalize().is_some_and(|n| n.y.abs() >= FLAT))
        .filter(|t| {
            let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
            lo.cmple(reach).all() && hi.cmpge(-reach).all()
        })
        .flat_map(|t| t.map(|p| p.to_array()))
        .collect();
    (!pos.is_empty()).then(|| Mesh::new(PrimitiveTopology::TriangleList, default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos))
}

/// A ground triangle's normal at least this far up (cos 45°): the court, the run-off, steps and terraces, not walls,
/// fences or the net.
const FLAT: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// B879: the player shadows fall on a court mod's own ground (`root` the game-space root it's drawn under, `tris` its
/// triangles there), in place of the hidden layout court's. With none around the court the players stay in the sun's
/// map.
pub fn spawn_ground_tris(commands: &mut Commands, root: Entity, tris: Vec<[Vec3; 3]>) {
    let Some(mesh) = ground_mesh_of(&tris) else { return };
    commands.queue(move |world: &mut World| {
        let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
        world.insert_resource(Ground { root, mesh });
    });
}

/// A camera, picture and render layer for each new player figure.
fn lamps(mut commands: Commands, new: Query<Entity, (With<OwnShadow>, Without<Lamp>)>, taken: Query<&Lamp>, mut images: ResMut<Assets<Image>>) {
    let mut used: Vec<usize> = taken.iter().map(|l| l.layer).collect();
    for figure in &new {
        let Some(layer) = LAYERS.into_iter().find(|l| !used.contains(l)) else { continue };
        used.push(layer);
        // no pixels on the CPU side (the GPU starts it cleared)
        let image = images.add(Image { data: None, copy_on_resize: false, ..Image::new_target_texture(SIZE, SIZE, TextureFormat::Rgba8Unorm, None) });
        let cam = commands
            .spawn((
                LampOf(figure),
                Camera3d::default(),
                // before the scene cameras, which draw its picture on the ground; cleared to alpha 0 (uncovered)
                Camera { order: -20, is_active: false, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() },
                RenderTarget::Image(ImageRenderTarget { handle: image.clone(), scale_factor: 1.0 }),
                (bevy::core_pipeline::tonemapping::Tonemapping::None, bevy::core_pipeline::tonemapping::DebandDither::Disabled),
                Msaa::Off,
                // a unit square, sized to the player by the camera's scale (`fit`): the size changes every frame and
                // a projection change would only reach the camera's matrix after this frame's transforms
                Projection::Orthographic(OrthographicProjection { near: 0.0, far: DEPTH, scaling_mode: ScalingMode::Fixed { width: 1.0, height: 1.0 }, ..OrthographicProjection::default_3d() }),
                Transform::default(),
                RenderLayers::layer(layer),
                // only the player's silhouette: no shadow cascades of its own
                bevy::pbr::ReusesShadowMaps,
            ))
            .id();
        commands.entity(figure).insert(Lamp { cam, image, layer, draw: None });
    }
}

/// Every mesh under a figure: on its camera's layer too (kept there if something resets its layers), drawn whatever
/// its bounds say (a skinned mesh's box doesn't follow the pose, and the light view is tight), and out of the sun's
/// map while the players cast their own.
#[allow(clippy::type_complexity)]
fn bodies(
    mut commands: Commands,
    g: Option<Res<Graphics>>,
    ground: Option<Res<Ground>>,
    figures: Query<(Entity, &Lamp)>,
    children: Query<&Children>,
    meshes: Query<(Option<&RenderLayers>, Has<Body>, Has<NotShadowCaster>, Has<Lifted>), With<Mesh3d>>,
    shown: Query<&InheritedVisibility>,
) {
    // a court with no ground for the draws (no shade frame or sun, or a court mod's hidden layout court) keeps the
    // players in the sun's map
    let lift = own(g.as_deref()) && ground_drawn(ground.as_deref(), &shown);
    for (figure, lamp) in &figures {
        for e in std::iter::once(figure).chain(children.iter_descendants(figure)) {
            let Ok((layers, body, unlit, lifted)) = meshes.get(e) else { continue };
            let mut c = commands.entity(e);
            if !body {
                c.try_insert((Body, NoFrustumCulling));
            }
            let mine = RenderLayers::layer(lamp.layer);
            match layers {
                None => _ = c.try_insert(RenderLayers::from_layers(&[0, lamp.layer])),
                Some(l) if !l.intersects(&mine) => _ = c.try_insert(l.union(&mine)),
                _ => {}
            }
            if lift && !unlit {
                c.try_insert((NotShadowCaster, Lifted));
            } else if !lift && lifted {
                c.try_remove::<(NotShadowCaster, Lifted)>();
            }
        }
    }
}

/// Each figure's ground draw (under the court root, at the hole's shadow strength), shown while the players cast
/// their own.
fn draws(
    mut commands: Commands,
    g: Option<Res<Graphics>>,
    ground: Option<Res<Ground>>,
    look: Option<Res<crate::weather::CourtLook>>,
    gs: Res<Assets<crate::gs::GsMaterial>>,
    mut figures: Query<&mut Lamp>,
    mut vis: Query<&mut Visibility>,
    mut materials: ResMut<Assets<PlayerShadowMaterial>>,
    draws: Query<&MeshMaterial3d<PlayerShadowMaterial>>,
) {
    let Some(ground) = ground else { return };
    let shown = own(g.as_deref());
    let darken = look.and_then(|l| l.holes.iter().find_map(|id| gs.get(*id)).map(|m| m.uniform.shadow)).unwrap_or(0.0);
    for mut lamp in &mut figures {
        // a new court: a new draw under its root
        if lamp.draw.is_none_or(|(root, d)| root != ground.root || vis.get(d).is_err()) {
            if commands.get_entity(ground.root).is_err() {
                continue;
            }
            let mat = materials.add(PlayerShadowMaterial { darken: Vec4::new(darken, 0.0, 0.0, 0.0), texture: lamp.image.clone(), uv_from_world: Mat4::ZERO });
            let v = if shown { Visibility::Inherited } else { Visibility::Hidden };
            let d = commands.spawn((Mesh3d(ground.mesh.clone()), MeshMaterial3d(mat), NotShadowCaster, NotShadowReceiver, Transform::default(), v, ChildOf(ground.root))).id();
            lamp.draw = Some((ground.root, d));
            continue;
        }
        let Some((_, d)) = lamp.draw else { continue };
        if let Ok(mut v) = vis.get_mut(d) {
            v.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        }
        if let Ok(m) = draws.get(d)
            && materials.get(&m.0).is_some_and(|m| m.darken.x != darken)
        {
            materials.get_mut(&m.0).unwrap().darken.x = darken;
        }
    }
}

/// A figure gone (the match over): its camera and ground draw go too.
fn gone(mut commands: Commands, cams: Query<(Entity, &LampOf)>, figures: Query<&Lamp>, draws: Query<(), With<MeshMaterial3d<PlayerShadowMaterial>>>, all: Query<Entity, With<MeshMaterial3d<PlayerShadowMaterial>>>) {
    let mut kept = Vec::new();
    for (cam, of) in &cams {
        match figures.get(of.0) {
            Ok(lamp) => kept.extend(lamp.draw.map(|(_, d)| d)),
            Err(_) => commands.entity(cam).try_despawn(),
        }
    }
    for d in &all {
        if !kept.contains(&d) && draws.contains(d) {
            commands.entity(d).try_despawn();
        }
    }
}

/// The light view of `points` (Bevy world) seen along the sun (`rot`: the view's rotation, looking down its −z):
/// the camera's transform (a unit orthographic square scaled to the points' extent across the light plus [`PAD`],
/// centred on them along it) and the matrix taking a world position to its (u, v) in the picture (0..1, v down).
fn frame(points: impl IntoIterator<Item = Vec3>, rot: Quat) -> Option<(Transform, Mat4)> {
    let inv = rot.inverse();
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for p in points {
        let q = inv * p;
        (lo, hi) = (lo.min(q), hi.max(q));
    }
    if lo.x > hi.x {
        return None;
    }
    let (lo, hi) = (lo - PAD, hi + PAD);
    let size = hi - lo;
    let centre = Vec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, (lo.z + hi.z) * 0.5 + DEPTH * 0.5);
    let t = Transform { translation: rot * centre, rotation: rot, scale: Vec3::new(size.x, size.y, 1.0) };
    // view x, y in −½..½ → u = ½ + x, v = ½ − y
    let to_uv = Mat4::from_cols(Vec4::X, -Vec4::Y, Vec4::ZERO, Vec4::new(0.5, 0.5, 0.0, 1.0));
    Some((t, to_uv * t.to_matrix().inverse()))
}

/// The sun's light view rotation: looking along the shadow direction (Bevy world).
fn light_rotation(sun: &super::Sun) -> Option<Quat> {
    // game (x, y, z) is Bevy (x, −y, −z)
    let d = Vec3::new(sun.dir.x, -sun.dir.y, -sun.dir.z).try_normalize()?;
    let up = if d.y.abs() > 0.999 { Vec3::Z } else { Vec3::Y };
    Some(Transform::default().looking_to(d, up).rotation)
}

/// Each frame, after the transforms: each player camera framed on its figure's joints and rigid parts (the racket)
/// along the sun, and its ground draw told where the picture lies. On only while the players cast their own and the
/// figure is shown.
#[allow(clippy::type_complexity)]
fn fit(
    g: Option<Res<Graphics>>,
    sun: Option<Res<super::Sun>>,
    ground: Option<Res<Ground>>,
    figures: Query<(Entity, &Lamp, &crate::character::Rig, &InheritedVisibility)>,
    children: Query<&Children>,
    rigid: Query<(&GlobalTransform, &bevy::camera::primitives::Aabb, &InheritedVisibility), (With<Body>, Without<SkinnedMesh>, Without<Camera>)>,
    joints: Query<&GlobalTransform, Without<Camera>>,
    mut cams: Query<(&mut Camera, &mut Transform, &mut GlobalTransform), With<LampOf>>,
    draws: Query<&MeshMaterial3d<PlayerShadowMaterial>>,
    mut materials: ResMut<Assets<PlayerShadowMaterial>>,
    court: Query<&InheritedVisibility>,
) {
    let rot = sun.as_deref().and_then(light_rotation).filter(|_| own(g.as_deref()) && ground_drawn(ground.as_deref(), &court));
    for (figure, lamp, rig, shown) in &figures {
        let Ok((mut cam, mut t, mut gt)) = cams.get_mut(lamp.cam) else { continue };
        let fitted = rot.filter(|_| shown.get()).and_then(|rot| {
            let bones = rig.joints.iter().filter_map(|&j| joints.get(j).ok()).map(|j| j.translation());
            let parts = children.iter_descendants(figure).filter_map(|e| rigid.get(e).ok()).filter(|(_, _, v)| v.get()).flat_map(|(gt, b, _)| {
                let (c, h) = (Vec3::from(b.center), Vec3::from(b.half_extents));
                (0..8).map(move |i| gt.transform_point(c + h * Vec3::new([-1.0, 1.0][i & 1], [-1.0, 1.0][i >> 1 & 1], [-1.0, 1.0][i >> 2])))
            });
            frame(bones.chain(parts), rot)
        });
        if cam.is_active != fitted.is_some() {
            cam.is_active = fitted.is_some();
        }
        let Some((view, uv)) = fitted else { continue };
        *t = view;
        *gt = GlobalTransform::from(view);
        if let Some((_, d)) = lamp.draw
            && let Ok(m) = draws.get(d)
            && let Some(mut m) = materials.get_mut(&m.0)
        {
            m.uv_from_world = uv;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The systems' queries don't conflict (Bevy checks them on the first run).
    #[test]
    fn systems_run_together() {
        let mut app = App::new();
        app.insert_resource(Assets::<Image>::default())
            .insert_resource(Assets::<PlayerShadowMaterial>::default())
            .insert_resource(Assets::<crate::gs::GsMaterial>::default())
            .add_systems(Update, (lamps, bodies, draws, gone, fit));
        app.world_mut().spawn(OwnShadow);
        app.update();
        app.update();
    }

    /// B878: on High a player's shadow is drawn: its camera is on and framed on the player (every joint inside the
    /// picture, so the picture has the player's coverage), the player's meshes are on that camera's layer and out of
    /// the sun's map, and its ground draw is spawned under the court and shown, at the hole's darkening. Under a court
    /// mod (the layout court hidden) the players fall back into the sun's map and the camera stays off.
    #[test]
    fn on_high_a_player_shadow_is_drawn() {
        use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<PlayerShadowMaterial>>()
            .init_resource::<Assets<crate::gs::GsMaterial>>()
            .insert_resource(Graphics::HIGH)
            .insert_resource(super::super::Sun { dir: Vec3::new(-0.5877856, 0.7694209, 0.2499991), light: Vec3::ZERO, strength: 0.18, axes: [[0.0; 4]; 3] })
            .add_systems(Update, (lamps, bodies, draws, fit).chain());
        let (mut t, mut i, mut b) = (Assets::<StandardMaterial>::default(), Assets::<Image>::default(), Assets::<SkinnedMeshInverseBindposes>::default());
        let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
        let Ok(data) = crate::character::load_disc_with(&mut iso, 0, 0, &mut *meshes, &mut t, &mut i, &mut b, Some(&[])) else { return };
        let (body, ground) = (meshes.add(Cuboid::default()), meshes.add(Plane3d::default().mesh().size(40.0, 40.0)));
        let world = app.world_mut();
        let court = world.spawn((Transform::default(), InheritedVisibility::VISIBLE)).id();
        world.insert_resource(Ground { root: court, mesh: ground });
        // a standing player: feet, hips and head joints, and one mesh
        let joints: Vec<Entity> = [0.0, 0.9, 1.7].map(|y| world.spawn(GlobalTransform::from_translation(Vec3::new(2.0, y, 9.0))).id()).into();
        let figure = world.spawn((OwnShadow, crate::character::Rig { data: std::sync::Arc::new(data), joints: joints.clone() }, InheritedVisibility::VISIBLE)).id();
        let part = world.spawn((Mesh3d(body), Transform::default(), ChildOf(figure))).id();
        for _ in 0..3 {
            app.update();
        }
        let world = app.world_mut();
        let lamp = world.get::<Lamp>(figure).expect("a camera for the player");
        let (cam, layer, (root, draw)) = (lamp.cam, lamp.layer, lamp.draw.expect("its ground draw spawned"));
        assert_eq!((root, world.get::<ChildOf>(draw).map(|c| c.parent())), (court, Some(court)), "drawn under the court");
        assert_eq!(world.get::<Visibility>(draw), Some(&Visibility::Inherited), "the ground draw shown");
        assert!(world.get::<Camera>(cam).unwrap().is_active, "the player's camera draws");
        let e = world.entity(part);
        assert!(e.get::<RenderLayers>().is_some_and(|l| l.intersects(&RenderLayers::layer(layer))), "the player on its camera's layer");
        assert!(e.contains::<NotShadowCaster>() && e.contains::<Lifted>(), "the player out of the sun's map");
        // the picture covers the player: every joint lands inside it, and the camera's view is the material's
        let mat = world.get::<MeshMaterial3d<PlayerShadowMaterial>>(draw).unwrap().0.clone();
        let uv = world.resource::<Assets<PlayerShadowMaterial>>().get(&mat).unwrap().uv_from_world;
        let view = world.get::<GlobalTransform>(cam).unwrap().to_matrix().inverse();
        for j in &joints {
            let p = world.get::<GlobalTransform>(*j).unwrap().translation();
            let (at, v) = (uv * p.extend(1.0), view.transform_point3(p));
            assert!(at.x > 0.0 && at.x < 1.0 && at.y > 0.0 && at.y < 1.0 && v.z < 0.0 && v.z > -DEPTH, "{at} {v}");
        }
        // a court mod: the layout court hidden, its ground takes no shadow
        world.entity_mut(court).insert(InheritedVisibility::HIDDEN);
        app.update();
        let world = app.world();
        assert!(!world.get::<Camera>(cam).unwrap().is_active, "the camera off");
        let e = world.entity(part);
        assert!(!e.contains::<NotShadowCaster>() && !e.contains::<Lifted>(), "the player back in the sun's map");
    }

    /// The ground draw's (u, v) lands where the camera draws the point: the camera's unit square after its transform,
    /// x right, y up; and a point's shadow, along the sun on the ground, has the point's (u, v).
    #[test]
    fn picture_lies_under_the_player_along_the_sun() {
        let sun = super::super::Sun { dir: Vec3::new(-0.5877856, 0.7694209, 0.2499991), light: Vec3::ZERO, strength: 0.18, axes: [[0.0; 4]; 3] };
        let rot = light_rotation(&sun).unwrap();
        let body = [Vec3::new(2.0, 0.0, 9.0), Vec3::new(2.3, 1.8, 9.2), Vec3::new(1.6, 1.2, 9.4)];
        let (t, uv) = frame(body, rot).unwrap();
        let d = Vec3::new(sun.dir.x, -sun.dir.y, -sun.dir.z).normalize();
        for p in body {
            let view = t.to_matrix().inverse().transform_point3(p);
            let at = uv * p.extend(1.0);
            assert!((at.x - (0.5 + view.x)).abs() < 1e-5 && (at.y - (0.5 - view.y)).abs() < 1e-5, "{at} {view}");
            // inside the picture, by at least the padding, and inside the depth
            assert!(at.x > 0.0 && at.x < 1.0 && at.y > 0.0 && at.y < 1.0, "{at}");
            assert!(view.z < 0.0 && view.z > -DEPTH, "{view}");
            // its shadow on the ground (y 0)
            let ground = p + d * (-p.y / d.y);
            let g = uv * ground.extend(1.0);
            assert!((g.x - at.x).abs() < 1e-4 && (g.y - at.y).abs() < 1e-4, "{g} {at}");
        }
        // the head is higher than the feet: nearer the top of the picture (the sun comes from above)
        let (feet, head) = (uv * body[0].extend(1.0), uv * body[1].extend(1.0));
        assert!(head.y < feet.y, "{head} {feet}");
        // the picture is fitted: its size across the light is the body's extent plus the padding each side
        assert!(t.scale.x < 3.5 && t.scale.y < 3.5, "{}", t.scale);
        assert!(frame([], rot).is_none());
    }
    /// B879: a court mod's ground for the player shadows keeps the flat triangles reaching into the court's
    /// surroundings, either winding, and leaves out walls and what lies far off.
    #[test]
    fn a_court_mod_ground_keeps_the_flat_triangles_around_the_court() {
        let flat = [Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0)];
        let flipped = [flat[0], flat[2], flat[1]];
        // a big run-off triangle with only a corner inside, a terrace step 2 m up
        let reaching = [Vec3::new(15.0, 0.0, 20.0), Vec3::new(60.0, 0.0, 20.0), Vec3::new(15.0, 0.0, 80.0)];
        let step = flat.map(|p| p + Vec3::new(0.0, -2.0, 14.0));
        let wall = [Vec3::new(-1.0, 0.0, 5.0), Vec3::new(1.0, 0.0, 5.0), Vec3::new(0.0, -2.0, 5.0)];
        let far = flat.map(|p| p + Vec3::new(0.0, 0.0, 40.0));
        let high = flat.map(|p| p + Vec3::new(0.0, -6.0, 0.0));
        let mesh = ground_mesh_of(&[flat, wall, flipped, far, reaching, high, step]).expect("a ground");
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
        let kept: Vec<Vec3> = pos.iter().map(|&p| Vec3::from(p)).collect();
        assert_eq!(kept, [flat, flipped, reaching, step].concat());
        assert!(ground_mesh_of(&[wall, far]).is_none());
    }
    /// B879: under a court mod the mod's ground takes the place of the hidden layout court's: the players' cameras
    /// draw and the players leave the sun's map.
    #[test]
    fn a_court_mod_ground_replaces_the_hidden_layout_court() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<PlayerShadowMaterial>>()
            .init_resource::<Assets<crate::gs::GsMaterial>>()
            .insert_resource(Graphics::HIGH)
            .add_systems(Update, (lamps, bodies).chain());
        let world = app.world_mut();
        let space = world.spawn((Transform::default(), InheritedVisibility::VISIBLE)).id();
        let disc = world.spawn((Transform::default(), InheritedVisibility::HIDDEN)).id();
        let mesh = world.resource_mut::<Assets<Mesh>>().add(Plane3d::default().mesh().size(40.0, 40.0));
        world.insert_resource(Ground { root: disc, mesh });
        let figure = world.spawn(OwnShadow).id();
        let part = world.spawn((Mesh3d(Handle::default()), ChildOf(figure))).id();
        app.update();
        app.update();
        assert!(!app.world().entity(part).contains::<Lifted>(), "the hidden layout court's ground takes no shadow");
        let flat = [Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0)];
        let mut commands = app.world_mut().commands();
        spawn_ground_tris(&mut commands, space, vec![flat]);
        app.world_mut().flush();
        app.update();
        app.update();
        assert_eq!(app.world().resource::<Ground>().root, space);
        assert!(app.world().entity(part).contains::<Lifted>(), "the players out of the sun's map");
    }

    /// B893: every disc court, Grand Palais (court 7, indoor, no sun-shade map) included, has a sun and, in its hole
    /// model for hole 1 (each season's), ground around the court, so on High its players cast their own sharp
    /// shadows: a court whose sun or hole fails to read would silently fall back to the sun map's soft blob.
    #[test]
    fn every_court_has_a_ground_for_the_player_shadows() {
        use hst_data::{layout, mdl, mtl, xb::Archive};
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let mut courts = Vec::new();
        for n in 1..=20usize {
            let Ok(cmn) = iso.read(&format!("COURT/{n:02}/CMN.XB")) else { continue };
            let sun = super::super::Sun::read(&mut iso, n);
            assert!(sun.is_some(), "court {n}: no sun");
            let arc = Archive::parse(&cmn).unwrap();
            let list = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(&format!("entry_c{n:02}.txt"))).and_then(|e| arc.read(e).ok());
            let list = layout::entries(&String::from_utf8_lossy(&list.unwrap_or_else(|| panic!("court {n}: no entry list"))));
            let archives: Vec<Vec<u8>> = ["CMN.XB", "GRD01.XB", "HOL01.XB", "SSN1/HOL01.XB"].iter().filter_map(|a| iso.read(&format!("COURT/{n:02}/{a}")).ok()).collect();
            for season in 0..2 {
                let holes: Vec<&str> = list.iter().filter(|e| e.dir == "hole" && e.stem.contains("_h01") && layout::in_season(&e.stem, season)).map(|e| e.stem.as_str()).collect();
                let mut ground = false;
                for data in &archives {
                    let arc = Archive::parse(data).unwrap();
                    for e in arc.entries.iter().filter(|e| e.name.to_ascii_lowercase().ends_with(".mdl")) {
                        let stem = &e.name[..e.name.len() - 4];
                        if !holes.contains(&stem.rsplit(['\\', '/']).next().unwrap_or(stem).to_ascii_lowercase().as_str()) {
                            continue;
                        }
                        let sib = |ext: &str| arc.find(&format!("{stem}.{ext}")).and_then(|x| arc.read(x).ok());
                        let (Ok(model), Some(m)) = (mdl::parse(&arc.read(e).unwrap()), sib("MTL")) else { continue };
                        let Ok(mats) = mtl::parse(&m, sib("MTI").as_deref()) else { continue };
                        ground |= ground_mesh(&model, &mats).is_some();
                    }
                }
                assert!(ground, "court {n} season {season}: no ground for the player shadows in {holes:?}");
            }
            courts.push(n);
        }
        assert!(courts.contains(&7) && courts.len() >= 10, "{courts:?}");
    }
}
