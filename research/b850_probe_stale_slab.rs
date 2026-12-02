//! B850 probe (copy into crates/hst-base/examples/ to run): does an entity whose mesh asset is rewritten in place keep drawing from the
//! mesh's old place in the vertex slab when nothing about the entity changes (`NoFrustumCulling`, so no Aabb update)?
//! Args: `cull` (no NoFrustumCulling, Bevy's Aabb path) or `nocull`.
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::camera::{ImageRenderTarget, RenderTarget, ScalingMode};
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy::render::gpu_readback::{Readback, ReadbackComplete};

#[derive(Resource)]
struct S {
    img: Handle<Image>,
    a: Handle<Mesh>,
    frame: u32,
    nocull: bool,
}

fn quad(x0: f32, y0: f32, x1: f32, y1: f32) -> Mesh {
    let p = vec![[x0, y0, 0.0], [x1, y0, 0.0], [x1, y1, 0.0], [x0, y0, 0.0], [x1, y1, 0.0], [x0, y1, 0.0]];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 6])
}

#[derive(Resource, Default)]
struct AId(AssetId<Mesh>);

fn watch(id: Res<AId>, alloc: Res<bevy::render::mesh::allocator::MeshAllocator>, mut last: Local<Option<std::ops::Range<u32>>>) {
    let r = alloc.mesh_vertex_slice(&id.0).map(|s| s.range);
    if r != *last {
        println!("A's vertices now at {r:?}");
        *last = r;
    }
}

fn main() {
    let nocull = std::env::args().any(|a| a == "nocull");
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: None, exit_condition: bevy::window::ExitCondition::DontExit, close_when_requested: false, ..default() }))
        .insert_resource(S { img: Handle::default(), a: Handle::default(), frame: 0, nocull })
        .add_systems(Startup, setup)
        .add_systems(Update, step)
        ;
    app.sub_app_mut(bevy::render::RenderApp)
        .init_resource::<AId>()
        .add_systems(bevy::render::ExtractSchedule, |main: Res<bevy::render::MainWorld>, mut id: ResMut<AId>| id.0 = main.resource::<S>().a.id())
        .add_systems(bevy::render::Render, watch.in_set(bevy::render::RenderSystems::PrepareResources));
    app.run();
}

fn setup(mut c: Commands, mut s: ResMut<S>, mut images: ResMut<Assets<Image>>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let mut img = Image::new_target_texture(64, 64, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, None);
    img.texture_descriptor.usage |= bevy::render::render_resource::TextureUsages::COPY_SRC;
    s.img = images.add(img);
    // a small quad in the top-left corner
    s.a = meshes.add(quad(-1.0, 0.5, -0.5, 1.0));
    let m = mats.add(StandardMaterial { base_color: Color::srgb(1.0, 0.0, 1.0), unlit: true, ..default() });
    let mut e = c.spawn((Mesh3d(s.a.clone()), MeshMaterial3d(m.clone()), Transform::default()));
    if s.nocull {
        e.insert(NoFrustumCulling);
    }
    // B right after A in the slab, bottom-right corner
    let b = meshes.add(quad(0.5, -1.0, 1.0, -0.5));
    c.spawn((Mesh3d(b), MeshMaterial3d(m), Transform::default(), NoFrustumCulling));
    c.spawn((
        Camera3d::default(),
        Camera { clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() },
        RenderTarget::Image(ImageRenderTarget { handle: s.img.clone(), scale_factor: 1.0 }),
        Msaa::Off,
        Projection::Orthographic(OrthographicProjection { scaling_mode: ScalingMode::Fixed { width: 2.0, height: 2.0 }, ..OrthographicProjection::default_3d() }),
        Transform::from_xyz(0.0, 0.0, 5.0),
    ));
}

fn step(mut c: Commands, mut s: ResMut<S>, mut meshes: ResMut<Assets<Mesh>>, mut exit: MessageWriter<AppExit>) {
    s.frame += 1;
    let read = |c: &mut Commands, tag: &'static str, img: Handle<Image>| {
        c.spawn(Readback::texture(img)).observe(move |ev: On<ReadbackComplete>, mut c: Commands| {
            let lit = ev.data.chunks(4).filter(|p| p[0] > 128 && p[2] > 128).count();
            println!("{tag}: {lit} of 4096 pixels magenta");
            c.entity(ev.entity).despawn();
        });
    };
    match s.frame {
        30 => read(&mut c, "before", s.img.clone()),
        40 => {
            // A grows to 12 vertices (whole view + its old corner): it no longer fits its old place
            let mut big = quad(-1.0, -1.0, 1.0, 1.0);
            let mut p: Vec<[f32; 3]> = big.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().to_vec();
            p.extend_from_slice(&[[-1.0, 0.5, 0.0], [-0.5, 0.5, 0.0], [-0.5, 1.0, 0.0], [-1.0, 0.5, 0.0], [-0.5, 1.0, 0.0], [-1.0, 1.0, 0.0]]);
            big.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
            big.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 12]);
            *meshes.get_mut(&s.a).unwrap() = big;
        }
        60 => read(&mut c, "after", s.img.clone()),
        90 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
