//! B850a: the menus' hand is plain meshes of its own, posed once, and the same after a match as before it.

use super::*;
use bevy::mesh::morph::MorphWeights;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use std::time::Duration;

/// The game's arguments, on the disc at the repository root.
fn args() -> Args {
    Args {
        iso: hst_data::fixture::ISO_PATH.into(),
        archives: vec![],
        shot: None,
        shot_at: 0.5,
        radius: None,
        ball: false,
        court: 0,
        stage: None,
        play: false,
        singles: true,
        chars: vec![],
        outfits: vec![],
        viewer: None,
        sound: None,
        music: false,
        umpire: 4,
        sets: 1,
        games: 4,
        pads: None,
    }
}

/// A bare app with the assets the hand and the intro's banner use.
fn bare() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<SkinnedMeshInverseBindposes>();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));
    app.insert_resource(args());
    app
}

/// The menu's hand set up from the disc, with a hand quad on the page. None without the ISO.
fn app() -> Option<App> {
    if !hst_data::fixture::has_iso() {
        return None;
    }
    let mut app = bare();
    app.add_systems(Startup, (setup, quad).chain()).add_systems(Update, tick);
    app.update();
    assert!(app.world().contains_resource::<Cursor>(), "no hand made from the disc");
    Some(app)
}

/// A hand quad on the page as soon as the hand is made (the menu's pages draw one from their first frame).
fn quad(mut commands: Commands, cursor: Option<Res<Cursor>>) {
    if let Some(c) = cursor {
        commands.spawn((ImageNode::new(c.image.clone()), Node::default(), InheritedVisibility::VISIBLE));
    }
}

/// The entity turning the hand (the parent of every mesh on its layer).
fn root(w: &mut World) -> Entity {
    find_root(w).expect("no hand parts")
}

/// The entity turning the hand, if there are hand parts.
fn find_root(w: &mut World) -> Option<Entity> {
    let mut q = w.query::<(&ChildOf, &RenderLayers, &Mesh3d)>();
    let roots: Vec<Entity> = q.iter(w).filter(|(_, l, _)| l.intersects(&RenderLayers::layer(LAYER))).map(|(c, _, _)| c.parent()).collect();
    assert!(roots.windows(2).all(|r| r[0] == r[1]), "hand parts under several roots");
    roots.first().copied()
}

/// The hand's parts: their meshes and materials.
fn parts(w: &mut World) -> Vec<(Entity, Handle<Mesh>, Handle<StandardMaterial>)> {
    let root = root(w);
    let mut q = w.query::<(Entity, &ChildOf, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>();
    q.iter(w).filter(|(_, c, _, _)| c.parent() == root).map(|(e, _, m, mat)| (e, m.0.clone(), mat.0.clone())).collect()
}

/// Everything the hand's image is drawn from: its turn, and per part its placement, vertex data, material and texture
/// pixels, in a fixed order.
fn look(app: &mut App) -> Vec<String> {
    let w = app.world_mut();
    let root = root(w);
    let found = parts(w);
    let (meshes, mats, images) = (w.resource::<Assets<Mesh>>(), w.resource::<Assets<StandardMaterial>>(), w.resource::<Assets<Image>>());
    let mut out: Vec<String> = found
        .iter()
        .map(|(e, m, mat)| {
            let mesh = meshes.get(m).unwrap();
            let attrs: Vec<String> = mesh.attributes().map(|(a, v)| format!("{}{:?}", a.name, v)).collect();
            let mat = mats.get(mat).unwrap();
            let pixels = mat.base_color_texture.as_ref().map(|t| images.get(t).unwrap().data.clone());
            let at = w.get::<Transform>(*e).unwrap();
            format!("{at:?} {attrs:?} {:?} {:?} {pixels:?}", mesh.indices(), (mat.unlit, mat.alpha_mode, mat.base_color, mat.perceptual_roughness, mat.double_sided, mat.cull_mode))
        })
        .collect();
    out.sort();
    out.insert(0, format!("{:?}", w.get::<Transform>(root).unwrap()));
    out
}

/// The hand is plain meshes, nothing skinned or morphed, each part with a mesh, material and texture of its own; it
/// fits the camera's view, fingertip right; and nothing changes it frame to frame.
#[test]
fn hand_is_fixed_plain_meshes_of_its_own() {
    let Some(mut app) = app() else { return };
    let w = app.world_mut();
    assert_eq!(w.query::<&SkinnedMesh>().iter(w).count(), 0, "a skinned hand part");
    assert_eq!(w.query::<&MorphWeights>().iter(w).count(), 0, "a morphed hand part");
    let found = parts(w);
    assert!(!found.is_empty(), "no hand parts");
    let mats = w.resource::<Assets<StandardMaterial>>();
    let textures: Vec<_> = found.iter().filter_map(|p| mats.get(&p.2).unwrap().base_color_texture.clone()).collect();
    let unique = |n: usize, mut ids: Vec<String>| {
        ids.sort();
        ids.dedup();
        ids.len() == n
    };
    assert!(unique(found.len(), found.iter().map(|p| format!("{:?}", p.1.id())).collect()), "hand parts share a mesh");
    assert!(unique(found.len(), found.iter().map(|p| format!("{:?}", p.2.id())).collect()), "hand parts share a material");
    assert!(unique(textures.len(), textures.iter().map(|t| format!("{:?}", t.id())).collect()), "hand parts share a texture");
    // in the camera's view (its box after the hand's turn), the fingertip the rightmost point near the middle height
    let [x, y, vw] = VIEW;
    let (hw, hh) = (vw * PAD / 2.0, vw * PAD / 4.0);
    let meshes = w.resource::<Assets<Mesh>>();
    let pts: Vec<Vec3> = found.iter().flat_map(|p| meshes.get(&p.1).unwrap().attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().iter().map(|v| turn().transform_point(Vec3::from(*v))).collect::<Vec<_>>()).collect();
    for p in &pts {
        assert!((p.x - x).abs() < hw && (p.y - y).abs() < hh, "a hand point {p} outside the camera's view");
    }
    let tip = pts.iter().copied().max_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
    assert!(tip.x > x && (tip.y - y).abs() < vw / 4.0, "the fingertip {tip} isn't at the right, mid height");
    let before = look(&mut app);
    for _ in 0..120 {
        app.update();
    }
    assert_eq!(look(&mut app), before, "the hand changed with nothing new");
}

/// The match intro's "Start the Match!" banner model, ticked by hand, and the frames its match has run.
#[derive(Resource)]
struct Banner(Effect, crate::effects::Shown, u32);

/// The match's quit while its banner is this many frames in (of its 90).
const QUIT_AT: u32 = 30;

/// The intro's banner as the intro makes it: its model from the disc's INPANE archive, on the call camera's layer.
fn banner(mut commands: Commands, args: Res<Args>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>) {
    let data = Iso::open(&args.iso).unwrap().read("AZUMA/INPANE/INPANE.XB0").unwrap();
    let arc = Archive::parse(&data).unwrap();
    let root = commands.spawn((Transform::default(), Visibility::default(), RenderLayers::layer(7))).id();
    let (mut effect, shown) = crate::effects::model(&arc, "azuma/inpane/courtpreview/i_gamestart_00", &mut commands, root, &mut meshes, &mut materials, &mut images, &mut bindposes).unwrap();
    effect.hold = true;
    effect.start();
    commands.insert_resource(Banner(effect, shown, 0));
}

/// The banner's frame: posed (joints, morphs, its materials' alpha), and the match quit `QUIT_AT` frames in, as the pause
/// menu's Save and Quit does (`AppExit`, turned into the way back to the menu).
fn run_banner(mut b: ResMut<Banner>, mut q: Query<(&mut Visibility, &mut MorphWeights)>, mut joints: Query<&mut Transform>, mut materials: ResMut<Assets<StandardMaterial>>, mut exit: MessageWriter<AppExit>) {
    let b = &mut *b;
    b.0.tick();
    crate::effects::pose(&b.0, &b.1, &mut q, &mut joints, &mut materials);
    b.2 += 1;
    if b.2 >= QUIT_AT {
        exit.write(AppExit::Success);
    }
}

/// The menu → a match quit during its intro (its "Start the Match!" banner part way through, the match's own pause
/// hand made) → the menu, through the game's real mode switch: back on the menu, the hand is a new one, built again,
/// and everything its image is drawn from is the same as in an app that never ran a match. Needs the ISO at the
/// repository root, skipped without.
#[test]
fn hand_after_a_match_is_rebuilt_unchanged() {
    use hst_play::mode::{Mode, Next};
    let Some(mut fresh) = app() else { return };
    fresh.update();
    let want = look(&mut fresh);

    let mut app = bare();
    app.add_plugins((bevy::window::WindowPlugin { primary_window: Some(Window::default()), exit_condition: bevy::window::ExitCondition::DontExit, ..default() }, hst_play::mode::plugin));
    let menu = || Mode::new(|app| _ = app.add_systems(Startup, (setup, quad).chain()).add_systems(Update, tick));
    let until = |app: &mut App, done: &dyn Fn(&mut World) -> bool, what: &str| {
        // the switch waits on real time too (the old mode's last frame)
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            app.update();
            if done(app.world_mut()) {
                return;
            }
        }
        panic!("never {what}");
    };
    app.world_mut().resource_mut::<Next>().0 = Some(menu());
    until(&mut app, &|w| w.contains_resource::<Cursor>() && w.resource::<Next>().0.is_none(), "on the menu");
    app.update();
    let old = root(app.world_mut());
    let game = Mode::new(|app| _ = app.add_systems(Startup, (setup, banner)).add_systems(Update, (tick, run_banner))).back(menu());
    app.world_mut().resource_mut::<Next>().0 = Some(game);
    until(&mut app, &|w| w.get_resource::<Banner>().is_some_and(|b| b.2 > 0), "in the match's intro");
    until(&mut app, &|w| !w.contains_resource::<Banner>() && w.contains_resource::<Cursor>() && find_root(w).is_some_and(|r| r != old), "back on the menu");
    app.update();
    app.update();
    assert!(app.world().get_entity(old).is_err(), "the menu's hand from before the match outlived it");
    let w = app.world_mut();
    assert_eq!(w.query::<&SkinnedMesh>().iter(w).count(), 0, "the banner's parts outlived the match");
    assert_eq!(look(&mut app), want, "the hand after a match differs from a fresh one");
}
