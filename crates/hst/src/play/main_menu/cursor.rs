//! The menus' pointing hand (B40e1): the original's menu overlay draws `MENU00B.XB0`'s `menu/3d/cursor` model, a
//! 3D hand. Drawn here by its own camera into an image that the layout's `Tex::Cursor` quads show, so the hand stays
//! a quad of the 640×448 layout at any aspect ratio. The match's pause menu points with it too (B179, `play/menu.rs`),
//! and the end screen (B764).
//!
//! B850a: the hand is built from scratch each time a menu starts (the mode switch drops it with everything else at a
//! match, so a return from one builds it again): the model's pose on the first frame of `cursor.ani` (fingertip right,
//! the pose the original holds while the cursor moves) is worked out here once, into plain meshes of its own, with
//! its own materials and its own copies of its textures, none shared with anything else and none skinned, morphed,
//! animated or swapped for a texture pack's after that. So nothing a match draws or leaves on the GPU can bend or
//! tint it (the user saw it pink and pulled apart after quitting matches: B714, B830, B850). It doesn't wag. It's
//! untinted: every menu draws its quad white.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ImageRenderTarget, RenderTarget, ScalingMode};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use hst_data::{ani, iso::Iso, mdl, mor, mtl, xb::Archive};
use hst_sim::effect::Effect;

use crate::Args;

/// Its render layer (the select's previews use 1–4 and 6).
const LAYER: usize = 8;
/// How many times the layout's 64×32 `Tex::Cursor` quad the image covers (same centre): room for the finger and
/// wrist of `cursor.ani`, which rise well above the fingertip-right pose (B146), as the original draws it uncropped.
pub(in crate::play) const PAD: f32 = 3.0;
/// The image: the padded quad at 4×.
const SIZE: UVec2 = UVec2::new((256.0 * PAD) as u32, (128.0 * PAD) as u32);
/// The box the quad's 64×32 shows (x, y centre after the root's turn; width; the height is half of it): the hand and
/// fingers, fingertip right as the original's; the camera sees `PAD` times it.
const VIEW: [f32; 3] = [-0.11, -0.02, 0.35];
/// The model in the menu's archive.
const MODEL: &str = "menu/3d/cursor";

/// The camera drawing the hand's image.
#[derive(Component)]
pub(in crate::play) struct CursorCamera;

#[derive(Resource)]
pub(in crate::play) struct Cursor {
    pub(in crate::play) image: Handle<Image>,
}

/// One part of the posed hand: its mesh, and its material with its own copy of its texture.
struct Part {
    mesh: Mesh,
    material: StandardMaterial,
    texture: Option<Image>,
}

/// The hand's turn: game space (y down) → Bevy, seen from the side the original shows: fingertip right, back of the
/// hand front.
fn turn() -> Transform {
    Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::PI))
}

/// The hand's material as the menus light it: the original lights it (VU1), lit here by its own light from the front
/// and above, mid-grey with darker edges and a lighter back as the original's (Options screen, B135), solid (blended,
/// its palm and curled fingers showed through the back in draw order).
fn material(m: &mtl::Material, texture: Option<Handle<Image>>) -> StandardMaterial {
    let [r, g, b, a] = m.color;
    StandardMaterial {
        base_color: Color::linear_rgba(r, g, b, a),
        base_color_texture: texture,
        perceptual_roughness: 0.8,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// Each node's skinning matrix in `locals`' pose (bind space → the model's space posed).
fn skin_matrices(model: &mdl::Model, locals: &[[[f32; 4]; 4]]) -> Vec<Mat4> {
    let mut global: Vec<Mat4> = Vec::with_capacity(locals.len());
    for (i, l) in locals.iter().enumerate() {
        let l = Mat4::from_cols_array_2d(l);
        let g = match model.node_parent.get(i).copied().flatten() {
            Some(p) if p < i => global[p] * l,
            _ => l,
        };
        global.push(g);
    }
    global.iter().zip(&model.node_bind).map(|(g, b)| *g * Mat4::from_cols_array_2d(b).inverse()).collect()
}

/// The hand's parts in the first frame of `cursor.ani`, one per material, from the disc's menu archive.
fn posed(arc: &Archive) -> Result<Vec<Part>, String> {
    let get = |ext: &str| {
        let name = format!("{MODEL}.{ext}");
        arc.entries.iter().find(|e| e.name.replace('\\', "/").to_ascii_lowercase().ends_with(&name)).and_then(|e| arc.read(e).ok())
    };
    let need = |ext: &str| get(ext).ok_or(format!("{MODEL}.{ext} missing"));
    let model = mdl::parse(&need("mdl")?).map_err(|e| e.0)?;
    let mtl = mtl::parse(&need("mtl")?, get("mti").as_deref()).map_err(|e| e.0)?;
    let anim = ani::parse(&need("ani")?).map_err(|e| e.0)?;
    let none = mor::Tracks { ticks_per_frame: 1, tracks: vec![] };
    let mut effect = Effect::new(&model, &anim, &none, &none, &mtl.materials);
    effect.start();
    let skin = skin_matrices(&model, &effect.locals());
    let at = |j: u16| skin.get(j as usize).copied().unwrap_or(Mat4::IDENTITY);

    let mut parts = Vec::new();
    for (m, mat) in mtl.materials.iter().enumerate() {
        let (mut pos, mut nrm, mut uv, mut col, mut idx) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (_, verts, tris, _) in model.skinned().into_iter().filter(|p| p.0 == m) {
            let base = pos.len() as u32;
            for v in &verts {
                let s = v.joints.iter().zip(v.weights).fold(Mat4::ZERO, |s, (&j, w)| s + at(j) * w);
                pos.push(s.transform_point3(Vec3::from(v.pos)).to_array());
                // the first two joints' pre-weighted normals, each turned by its own joint
                let n = at(v.joints[0]).transform_vector3(Vec3::from(v.normals[0])) + at(v.joints[1]).transform_vector3(Vec3::from(v.normals[1]));
                nrm.push(n.normalize_or(Vec3::Z).to_array());
                uv.push(v.uv);
                col.push(v.color.map(|c| c as f32 / 128.0));
            }
            idx.extend(tris.iter().flatten().map(|i| i + base));
        }
        if idx.is_empty() {
            continue;
        }
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
            .with_inserted_indices(Indices::U32(idx));
        // its own copy of the disc's texture: never a texture pack's or the upscaler's, which swap images in later
        let texture = mat.texture.and_then(|t| mtl.textures.get(t)).map(|t| {
            let mut img = hst_base::character::texture_image(t);
            img.asset_usage = RenderAssetUsages::default();
            img
        });
        // its texture is added and linked by `setup`
        parts.push(Part { mesh, material: material(mat, None), texture });
    }
    Ok(parts)
}

pub(in crate::play) fn setup(mut commands: Commands, args: Res<Args>, mut images: ResMut<Assets<Image>>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let Some(arc) = Iso::open(&args.iso).ok().and_then(|mut iso| iso.read("MENU/MENU00B.XB0").ok()) else { return };
    let Ok(arc) = Archive::parse(&arc) else { return };
    let parts = match posed(&arc) {
        Ok(p) => p,
        Err(e) => {
            warn!("menu hand: {e}");
            return;
        }
    };
    let layers = RenderLayers::layer(LAYER);
    let root = commands.spawn((turn(), Visibility::default(), layers.clone())).id();
    for p in parts {
        let mut material = p.material;
        material.base_color_texture = p.texture.map(|t| images.add(t));
        commands.spawn((Mesh3d(meshes.add(p.mesh)), MeshMaterial3d(materials.add(material)), Transform::default(), Visibility::default(), layers.clone(), ChildOf(root)));
    }
    commands.spawn((DirectionalLight { illuminance: 800.0, ..default() }, Transform::from_xyz(0.0, 3.0, 2.0).looking_at(Vec3::ZERO, Vec3::Y), layers.clone()));
    let image = images.add(Image::new_target_texture(SIZE.x, SIZE.y, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, None));
    let [x, y, w] = VIEW;
    let w = w * PAD;
    commands.spawn((
        Camera3d::default(),
        Camera { order: -1, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() },
        RenderTarget::Image(ImageRenderTarget { handle: image.clone(), scale_factor: 1.0 }),
        bevy::core_pipeline::tonemapping::Tonemapping::Linear, // P143: 0.19's None (0.20's None also drops dither and the clamp)
        Msaa::Off,
        Projection::Orthographic(OrthographicProjection { scaling_mode: ScalingMode::Fixed { width: w, height: w / 2.0 }, ..OrthographicProjection::default_3d() }),
        Transform::from_xyz(x, y, 10.0),
        AmbientLight { brightness: 50.0, ..default() },
        layers,
        CursorCamera,
    ));
    // B764: the end screen (hst-play) points with the same hand
    commands.insert_resource(crate::play::match_stats::next::Pointer(image.clone()));
    commands.insert_resource(Cursor { image });
    crate::debug_report::menu_hand(report);
}

/// B850b: the hand as the match debug report shows it back at the menu (`hst_play::debug_report`): whether it was
/// built, its image, camera, meshes, materials and textures loaded, how it's turned; and whether it's on screen.
pub(in crate::play) fn report(w: &mut World) -> (bool, String) {
    let Some(image) = w.get_resource::<Cursor>().map(|c| c.image.clone()) else { return (true, "  not built (the menus' MENU00B archive or its cursor model didn't load)".into()) };
    let quads = w.query::<(&ImageNode, &InheritedVisibility)>().iter(w).filter(|(i, v)| i.image == image && v.get()).count();
    let mut s = String::new();
    let size = w.resource::<Assets<Image>>().get(&image).map(|i| i.size());
    s += &format!("  image: {}\n", size.map_or("missing".into(), |s| format!("{}x{}", s.x, s.y)));
    s += &format!("  on screen: {quads} quad(s)\n");
    let cam = w.query_filtered::<&Camera, With<CursorCamera>>().iter(w).next().map(|c| c.is_active);
    s += &format!("  camera: {}\n", cam.map_or("gone".into(), |a| if a { "drawing".to_string() } else { "off".to_string() }));
    let layer = RenderLayers::layer(LAYER);
    let parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Option<Entity>)> = w
        .query::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &RenderLayers, Option<&ChildOf>)>()
        .iter(w)
        .filter(|(_, _, l, _)| l.intersects(&layer))
        .map(|(m, mat, _, p)| (m.0.clone(), mat.0.clone(), p.map(|p| p.parent())))
        .collect();
    let turn_ok = parts.first().and_then(|p| p.2).and_then(|r| w.get::<Transform>(r)).map(|t| t.rotation.angle_between(turn().rotation) < 1e-3);
    s += &format!("  turn as built: {}\n", turn_ok.map_or("root gone".into(), |ok| ok.to_string()));
    let meshes = w.resource::<Assets<Mesh>>();
    let mats = w.resource::<Assets<StandardMaterial>>();
    let images = w.resource::<Assets<Image>>();
    // a mesh uploaded and dropped from the main world (`RENDER_WORLD` only) has no vertices left to count: reading them panics
    let (mut loaded, mut gpu_only) = (0, 0);
    let (mut mat_ok, mut tex) = (0, (0, 0, 0));
    for (m, mat, _) in &parts {
        match meshes.get(m) {
            Some(m) if !m.asset_usage.contains(RenderAssetUsages::MAIN_WORLD) => gpu_only += 1,
            Some(m) if m.count_vertices() > 0 => loaded += 1,
            _ => {}
        }
        if let Some(mat) = mats.get(mat) {
            mat_ok += 1;
            if let Some(t) = &mat.base_color_texture {
                tex.0 += 1;
                if let Some(i) = images.get(t) {
                    tex.1 += 1;
                    tex.2 += usize::from(i.data.is_some());
                }
            }
        }
    }
    s += &format!("  meshes: {} of {} loaded with vertices, {} on the GPU only\n", loaded, parts.len(), gpu_only);
    s += &format!("  materials: {} of {} loaded; textures: {} of {} loaded ({} with their pixels kept)\n", mat_ok, parts.len(), tex.1, tex.0, tex.2);
    (quads > 0, s)
}

/// No hand on screen (a match, a replay): its camera stops drawing (B359); `show` turns it back on.
pub(in crate::play) fn tick(cursor: Option<Res<Cursor>>, hands: Query<(&ImageNode, &InheritedVisibility)>, mut cam: Query<&mut Camera, With<CursorCamera>>) {
    let Some(cursor) = cursor else { return };
    if let Ok(mut cam) = cam.single_mut()
        && cam.is_active
        && !hands.iter().any(|(img, vis)| img.image == cursor.image && vis.get())
    {
        cam.is_active = false;
    }
}

/// The hand's camera back on the frame a hand quad shows (after visibility is propagated, before the frame is
/// drawn), so a menu opening never shows a stale image. Only ever turns it on: `tick` turns it off, a frame later,
/// and the loading screen's pipeline warm-up can still turn it on to compile the hand's pipelines.
pub(in crate::play) fn show(cursor: Option<Res<Cursor>>, hands: Query<(&ImageNode, &InheritedVisibility)>, mut cam: Query<&mut Camera, With<CursorCamera>>) {
    let Some(cursor) = cursor else { return };
    if let Ok(mut cam) = cam.single_mut()
        && !cam.is_active
        && hands.iter().any(|(img, vis)| img.image == cursor.image && vis.get())
    {
        cam.is_active = true;
    }
}

#[cfg(test)]
#[path = "cursor_tests.rs"]
mod tests;
