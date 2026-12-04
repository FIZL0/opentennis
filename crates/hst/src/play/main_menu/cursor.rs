//! The menus' pointing hand (B40e1): the original's menu overlay draws `MENU00B.XB0`'s `menu/3d/cursor` model, a
//! skinned 3D hand playing `cursor.ani` (its fingers and wrist wag in place; the hand doesn't slide), not the pause
//! menu's swinging `hsm_yubi` sprite. Drawn here by its own camera into an image that the layout's `Tex::Cursor`
//! quads show, so the hand stays a quad of the 640×448 layout at any aspect ratio. The match's pause menu points with
//! it too (B179, `play/menu.rs`), in place of `hsm_yubi`.

use bevy::app::Propagate;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ImageRenderTarget, RenderTarget, ScalingMode};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::morph::MorphWeights;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;
use hst_data::{iso::Iso, xb::Archive};
use hst_sim::effect::Effect;

use crate::Args;
use crate::effects::Shown;

/// Its render layer (the select's previews use 1–4 and 6).
const LAYER: usize = 8;
/// How many times the layout's 64×32 `Tex::Cursor` quad the image covers (same centre): room for every frame of
/// `cursor.ani`, whose finger and wrist rise well above the fingertip-right pose (B146), as the original draws it uncropped.
pub(in crate::play) const PAD: f32 = 3.0;
/// The image: the padded quad at 4×.
const SIZE: UVec2 = UVec2::new((256.0 * PAD) as u32, (128.0 * PAD) as u32);
/// The box the quad's 64×32 shows (x, y centre after the root's turn; width; the height is half of it): the hand and
/// fingers of `cursor.ani`, fingertip right as the original's; the camera sees `PAD` times it.
const VIEW: [f32; 3] = [-0.11, -0.02, 0.35];

/// The camera drawing the hand's image.
#[derive(Component)]
pub(in crate::play) struct CursorCamera;

#[derive(Resource)]
pub(in crate::play) struct Cursor {
    pub(in crate::play) image: Handle<Image>,
    effect: Effect,
    shown: Shown,
    acc: f32,
    /// Where the hand quads were last frame: a change is a cursor move.
    at: Vec<(Val, Val)>,
    /// B830: the entity turning the hand to face the camera, and each material as `setup` left it: the hand's look,
    /// put back whenever a page opens ([`restore`]).
    root: Entity,
    looks: Vec<(Handle<StandardMaterial>, StandardMaterial)>,
    /// B830: the menu's page last seen (its screen and whether the Daily page is open over it; none in a match's pause
    /// menu), and whether the hand's look is due to be put back: a fresh hand, one that was off screen, a new page.
    page: Option<(super::Screen, bool)>,
    away: bool,
}

/// The hand's turn: game space (y down) → Bevy, seen from the side the original shows: fingertip right, back of the
/// hand front.
fn turn() -> Transform {
    Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::PI))
}

/// The hand's material as the menus light it, over the model's own (unlit, blended).
fn light(m: &mut StandardMaterial) {
    m.unlit = false;
    m.perceptual_roughness = 0.8;
    // a solid hand: blended (no depth write) its palm and curled fingers showed through the back in draw order
    m.alpha_mode = AlphaMode::Opaque;
    m.depth_bias = 0.0;
}

pub(in crate::play) fn setup(
    mut commands: Commands,
    args: Res<Args>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    let Some(arc) = Iso::open(&args.iso).ok().and_then(|mut iso| iso.read("MENU/MENU00B.XB0").ok()) else { return };
    let Ok(arc) = Archive::parse(&arc) else { return };
    let layers = RenderLayers::layer(LAYER);
    // P137: its wag loops forever: the menus still count as still while only the hand moves
    hst_base::calm::ambient_layer(LAYER);
    let root = commands.spawn((turn(), Visibility::default(), Propagate(layers.clone()))).id();
    let Ok((mut effect, shown)) = crate::effects::model(&arc, "menu/3d/cursor", &mut commands, root, &mut meshes, &mut materials, &mut images, &mut bindposes) else {
        commands.entity(root).despawn();
        return;
    };
    // the original lights it (VU1): lit here by its own light from the front and above, mid-grey with darker edges
    // and a lighter back as the original's (Options screen, context/b135/orig)
    let mut looks = Vec::new();
    for h in &shown.materials {
        if let Some(mut m) = materials.get_mut(h) {
            light(&mut m);
            looks.push((h.clone(), m.clone()));
        }
    }
    commands.spawn((DirectionalLight { illuminance: 800.0, ..default() }, Transform::from_xyz(0.0, 3.0, 2.0).looking_at(Vec3::ZERO, Vec3::Y), layers.clone()));
    // no MOR: without this the effect ends on its first frame
    effect.looping = true;
    effect.start();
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
    commands.insert_resource(Cursor { image, effect, shown, acc: 0.0, at: Vec::new(), root, looks, page: None, away: true });
    crate::debug_report::menu_hand(report);
}

/// B850b: the hand as the match debug report shows it back at the menu (`hst_play::debug_report`): whether it was
/// built, its image, camera, meshes and textures loaded, where its wag is and how it's turned; and whether it's on screen.
pub(in crate::play) fn report(w: &mut World) -> (bool, String) {
    let Some(c) = w.get_resource::<Cursor>() else { return (true, "  not built (the menus' MENU00B archive or its cursor model didn't load)".into()) };
    let shown = !c.at.is_empty();
    let mut s = String::new();
    let image = w.resource::<Assets<Image>>().get(&c.image).map(|i| i.size());
    s += &format!("  image: {}\n", image.map_or("missing".into(), |s| format!("{}x{}", s.x, s.y)));
    s += &format!("  on screen: {} quad(s), page {:?}, look due to be put back: {}\n", c.at.len(), c.page, c.away);
    let times = c.effect.times();
    s += &format!("  wag: frame {:.1} of {:.1}, looping {}\n", times.first().copied().unwrap_or(0.0), c.effect.clip.length, c.effect.looping);
    let turn_ok = w.get::<Transform>(c.root).map(|t| t.rotation.angle_between(turn().rotation) < 1e-3);
    s += &format!("  turn as built: {}\n", turn_ok.map_or("root gone".into(), |ok| ok.to_string()));
    let mats = w.resource::<Assets<StandardMaterial>>();
    let images = w.resource::<Assets<Image>>();
    let mut tex = (0, 0, 0);
    for (h, look) in &c.looks {
        let m = mats.get(h);
        if let Some(t) = m.and_then(|m| m.base_color_texture.as_ref()).or(look.base_color_texture.as_ref()) {
            tex.0 += 1;
            if let Some(i) = images.get(t) {
                tex.1 += 1;
                tex.2 += usize::from(i.data.is_some());
            }
        }
    }
    let same = c.looks.iter().filter(|(h, look)| mats.get(h).is_some_and(|m| m.base_color == look.base_color && m.alpha_mode == look.alpha_mode && m.unlit == look.unlit)).count();
    s += &format!("  materials: {} of {} loaded, {} as built; textures: {} of {} loaded ({} with their pixels kept)\n", c.looks.iter().filter(|(h, _)| mats.contains(h)).count(), c.looks.len(), same, tex.1, tex.0, tex.2);
    let materials = c.shown.materials.clone();
    let cam = w.query_filtered::<&Camera, With<CursorCamera>>().iter(w).next().map(|c| c.is_active);
    s += &format!("  camera: {}\n", cam.map_or("gone".into(), |a| if a { "drawing".to_string() } else { "off".to_string() }));
    let parts: Vec<(Handle<Mesh>, usize)> = w.query::<(&SkinnedMesh, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>().iter(w).filter(|(_, _, m)| materials.contains(&m.0)).map(|(sk, m, _)| (m.0.clone(), sk.joints.len())).collect();
    let meshes = w.resource::<Assets<Mesh>>();
    // a mesh uploaded and dropped from the main world (`RENDER_WORLD` only) has no vertices left to count: reading them panics
    let (mut loaded, mut gpu_only) = (0, 0);
    for (m, _) in &parts {
        match meshes.get(m) {
            Some(m) if !m.asset_usage.contains(RenderAssetUsages::MAIN_WORLD) => gpu_only += 1,
            Some(m) if m.count_vertices() > 0 => loaded += 1,
            _ => {}
        }
    }
    s += &format!("  meshes: {} of {} loaded with vertices, {} on the GPU only, joints {:?}\n", loaded, parts.len(), gpu_only, parts.iter().map(|p| p.1).collect::<Vec<_>>());
    (shown, s)
}

/// The clip at 60 Hz, from its start again at its end. As the original, every cursor move restarts `cursor.ani` at
/// frame 0: it opens with a still second, so a moving hand holds still and only wags once it has sat for ~1 s.
#[allow(clippy::too_many_arguments)]
pub(in crate::play) fn tick(
    cursor: Option<ResMut<Cursor>>,
    time: Res<Time>,
    hands: Query<(&ImageNode, &Node, &InheritedVisibility)>,
    mut q: Query<(&mut Visibility, &mut MorphWeights)>,
    mut joints: Query<&mut Transform>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cam: Query<&mut Camera, With<CursorCamera>>,
    mut parts: Query<(&mut SkinnedMesh, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(mut cursor) = cursor else { return };
    let c = &mut *cursor;
    let at: Vec<_> = hands.iter().filter(|(img, _, vis)| img.image == c.image && vis.get()).map(|(_, n, _)| (n.left, n.top)).collect();
    // no hand on screen (a match, a replay): its camera stops drawing (B359); `show` turns it back on
    if at.is_empty()
        && let Ok(mut cam) = cam.single_mut()
        && cam.is_active
    {
        cam.is_active = false;
    }
    if at != c.at {
        c.at = at;
        c.effect.start();
        c.acc = 0.0;
    }
    // B830: a page opens (another screen or the Daily page over it: `follow_page`, the hand back after a match or
    // anything that hid it): the hand's whole look goes back to how `setup` made it
    if c.at.is_empty() {
        c.away = true;
    } else if c.away {
        c.away = false;
        restore(c, &mut joints, &mut materials, &mut parts, &mut meshes, &mut images);
    }
    // P39: nothing to wag (a match in play): the hand's joints and morphs stay as they are; it starts over on showing
    if c.at.is_empty() {
        return;
    }
    c.acc += time.delta_secs() * 60.0;
    while c.acc >= 1.0 {
        c.acc -= 1.0;
        c.effect.tick();
        if c.effect.times()[0] >= c.effect.clip.length {
            c.effect.start();
        }
    }
    crate::effects::pose(&c.effect, &c.shown, &mut q, &mut joints, &mut materials);
}

/// B830: the menu's page (its screen, and whether the Daily page is open over it) changed: the hand's look is put back
/// on its next frame on screen (`tick`). The main menu's only: the match's pause menu has no pages of its own.
pub(super) fn follow_page(menu: Option<Res<super::Menu>>, cursor: Option<ResMut<Cursor>>) {
    let (Some(menu), Some(mut c)) = (menu, cursor) else { return };
    let page = Some((menu.screen, menu.net.daily.open));
    if c.page != page {
        c.page = page;
        c.away = true;
    }
}

/// B830: the hand back as `setup` made it, so nothing a match or another page left behind can bend or tint it (the user
/// saw it as a stretched pink sliver on the Daily page after leaving a match during its intro): its wag from frame 0
/// (posed by `tick` right after), its turn, each material as `setup` set it, its skins rebuilt by the renderer from
/// the joints as they stand, and its meshes and textures uploaded again where their data is still at hand.
fn restore(
    c: &mut Cursor,
    transforms: &mut Query<&mut Transform>,
    materials: &mut Assets<StandardMaterial>,
    parts: &mut Query<(&mut SkinnedMesh, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
) {
    c.effect.start();
    c.acc = 0.0;
    if let Ok(mut t) = transforms.get_mut(c.root) {
        *t = turn();
    }
    // a mutable borrow of an asset (`AssetMut`'s DerefMut) marks it changed, so the renderer uploads it again
    for (h, look) in &c.looks {
        if let Some(mut m) = materials.get_mut(h) {
            *m = look.clone();
        }
        if let Some(tex) = &look.base_color_texture
            && images.get(tex).is_some_and(|i| i.asset_usage.contains(RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD) && i.data.is_some())
            && let Some(mut i) = images.get_mut(tex)
        {
            let _: &mut Image = &mut i;
        }
    }
    for (mut skin, mesh, material) in parts.iter_mut() {
        if !c.shown.materials.contains(&material.0) {
            continue;
        }
        skin.set_changed();
        if meshes.get(&mesh.0).is_some_and(|m| m.asset_usage.contains(RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD))
            && let Some(mut m) = meshes.get_mut(&mesh.0)
        {
            let _: &mut Mesh = &mut m;
        }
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
