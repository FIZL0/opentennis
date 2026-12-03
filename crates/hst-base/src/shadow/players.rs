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
) {
    // a court with no ground for the draws (no shade frame or sun) keeps the players in the sun's map
    let lift = own(g.as_deref()) && ground.is_some();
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
) {
    let rot = sun.as_deref().and_then(light_rotation).filter(|_| own(g.as_deref()) && ground.is_some());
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
}
