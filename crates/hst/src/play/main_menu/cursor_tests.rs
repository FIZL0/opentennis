//! B830: the menus' hand keeps its look whatever a match left behind.

use super::*;
use std::time::Duration;

/// How many hand parts the renderer was told to rebuild their skins this frame.
#[derive(Resource, Default)]
struct Rebuilt(usize);

fn count(mut n: ResMut<Rebuilt>, parts: Query<(), Changed<SkinnedMesh>>) {
    n.0 = parts.iter().count();
}

/// The menu's hand set up from the disc, its wag held at frame 0 (no time passes). None without the ISO.
fn app() -> Option<App> {
    if !hst_data::fixture::has_iso() {
        return None;
    }
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<SkinnedMeshInverseBindposes>();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    app.insert_resource(args());
    app.init_resource::<Rebuilt>();
    app.add_systems(Startup, setup).add_systems(Update, (follow_page, tick, count).chain());
    app.update();
    assert!(app.world().contains_resource::<Cursor>(), "no hand made from the disc");
    Some(app)
}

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

/// A hand quad on the page.
fn show(app: &mut App) -> Entity {
    let image = app.world().resource::<Cursor>().image.clone();
    app.world_mut().spawn((ImageNode::new(image), Node::default(), InheritedVisibility::VISIBLE)).id()
}

/// The hand's joints' placements, its turn and its materials.
fn look(app: &mut App) -> (Vec<Transform>, Transform, Vec<StandardMaterial>) {
    let w = app.world_mut();
    let joints: Vec<Entity> = w.query::<&SkinnedMesh>().iter(w).next().expect("a skinned hand part").joints.clone();
    let c = w.resource::<Cursor>();
    let (root, handles) = (c.root, c.shown.materials.clone());
    let joints = joints.iter().map(|j| *w.get::<Transform>(*j).unwrap()).collect();
    let mats = w.resource::<Assets<StandardMaterial>>();
    (joints, *w.get::<Transform>(root).unwrap(), handles.iter().map(|h| mats.get(h).unwrap().clone()).collect())
}

/// What a match quit during its intro might leave on the hand: joints thrown about, the turn gone, the materials
/// unlit, see-through and pink.
fn spoil(app: &mut App) {
    let w = app.world_mut();
    let joints: Vec<Entity> = w.query::<&SkinnedMesh>().iter(w).flat_map(|s| s.joints.clone()).collect();
    for j in joints {
        *w.get_mut::<Transform>(j).unwrap() = Transform::from_xyz(40.0, -30.0, 5.0).with_scale(Vec3::splat(25.0));
    }
    let c = w.resource::<Cursor>();
    let (root, handles) = (c.root, c.shown.materials.clone());
    *w.get_mut::<Transform>(root).unwrap() = Transform::IDENTITY;
    let mut mats = w.resource_mut::<Assets<StandardMaterial>>();
    for h in handles {
        let mut m = mats.get_mut(&h).unwrap();
        m.unlit = true;
        m.alpha_mode = AlphaMode::Blend;
        m.base_color = Color::srgba(1.0, 0.2, 0.6, 0.5);
        m.perceptual_roughness = 0.1;
    }
}

fn same(a: &[StandardMaterial], b: &[StandardMaterial]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            a.unlit == b.unlit && a.alpha_mode == b.alpha_mode && a.base_color == b.base_color && a.perceptual_roughness == b.perceptual_roughness && a.depth_bias == b.depth_bias && a.base_color_texture == b.base_color_texture
        })
}

/// A new page (the Daily page opening over the main menu) puts the hand's look back too, with no match in between.
#[test]
fn a_new_page_puts_the_hand_back() {
    let Some(mut app) = app() else { return };
    app.insert_resource(super::super::Menu::default());
    show(&mut app);
    app.update();
    let before = look(&mut app);
    app.update();
    assert_eq!(app.world().resource::<Rebuilt>().0, 0, "the hand's skins rebuilt on a frame with nothing new");
    spoil(&mut app);
    app.world_mut().resource_mut::<super::super::Menu>().net.daily.open = true;
    app.update();
    let after = look(&mut app);
    assert_eq!(after.1, before.1);
    assert!(same(&after.2, &before.2));
    assert!(app.world().resource::<Rebuilt>().0 > 0);
}

/// The match intro's "Start the Match!" banner model, ticked by hand, and the frames its match has run.
#[derive(Resource)]
struct Banner(Effect, crate::effects::Shown, u32);

/// The match's quit while its banner is this many frames in (of its 90).
const QUIT_AT: u32 = 30;

/// A hand quad on the page as soon as the hand is made (the menu's pages draw one from their first frame).
fn quad(mut commands: Commands, cursor: Option<Res<Cursor>>) {
    if let Some(c) = cursor {
        commands.spawn((ImageNode::new(c.image.clone()), Node::default(), InheritedVisibility::VISIBLE));
    }
}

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

/// Every skinned hand part: its mesh's vertex data, its material, its texture's pixels and its skin's bind poses, in a
/// fixed order.
fn parts(app: &mut App) -> Vec<String> {
    let w = app.world_mut();
    let found: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Handle<SkinnedMeshInverseBindposes>)> =
        w.query::<(&SkinnedMesh, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>().iter(w).map(|(s, m, mat)| (m.0.clone(), mat.0.clone(), s.inverse_bindposes.clone())).collect();
    let (meshes, mats, images, binds) = (w.resource::<Assets<Mesh>>(), w.resource::<Assets<StandardMaterial>>(), w.resource::<Assets<Image>>(), w.resource::<Assets<SkinnedMeshInverseBindposes>>());
    let mut out: Vec<String> = found
        .iter()
        .map(|(m, mat, b)| {
            let mesh = meshes.get(m).unwrap();
            let attrs: Vec<String> = mesh.attributes().map(|(a, v)| format!("{}{:?}", a.name, v)).collect();
            let mat = mats.get(mat).unwrap();
            let pixels = mat.base_color_texture.as_ref().map(|t| images.get(t).unwrap().data.clone());
            format!("{attrs:?} {:?} {:?} {:?} {:?} {pixels:?} {:?}", mesh.indices(), (mat.unlit, mat.alpha_mode, mat.base_color, mat.perceptual_roughness, mat.depth_bias), mat.double_sided, mat.cull_mode, &binds.get(b).unwrap()[..])
        })
        .collect();
    out.sort();
    out
}

/// B830a: the menu → a match quit during its intro (its "Start the Match!" banner part way through) → the menu, through
/// the game's real mode switch: back on the menu, the hand is a new one (the switch dropped the old one and everything
/// on it), and it is the same hand, part for part (meshes, materials, textures, bind poses, joints, turn), as one made
/// in an app that never ran a match. So nothing a match or its intro does reaches the menu's hand in the game's own
/// world. Needs the ISO at the repository root, skipped without.
#[test]
fn hand_after_a_match_quit_during_its_intro_is_a_fresh_one() {
    use hst_play::mode::{Mode, Next};
    let Some(mut fresh) = app() else { return };
    show(&mut fresh);
    fresh.update();
    let want = (look(&mut fresh), parts(&mut fresh));

    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::window::WindowPlugin { primary_window: Some(Window::default()), exit_condition: bevy::window::ExitCondition::DontExit, ..default() },
        hst_play::mode::plugin,
    ));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<SkinnedMeshInverseBindposes>();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    app.insert_resource(args());
    let menu = || Mode::new(|app| _ = app.add_systems(Startup, (setup, quad).chain()).add_systems(Update, (follow_page, tick).chain()));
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
    let old = app.world().resource::<Cursor>().root;
    // the match: its own pause menu's hand (made at its start, as the menu's) and the intro's banner
    let game = Mode::new(|app| _ = app.add_systems(Startup, (setup, banner)).add_systems(Update, (tick, run_banner))).back(menu());
    app.world_mut().resource_mut::<Next>().0 = Some(game);
    until(&mut app, &|w| w.get_resource::<Banner>().is_some_and(|b| b.2 > 0), "in the match's intro");
    until(&mut app, &|w| !w.contains_resource::<Banner>() && w.get_resource::<Cursor>().is_some_and(|c| c.root != old), "back on the menu");
    let mut parts_left = app.world_mut().query::<&SkinnedMesh>();
    assert_eq!(parts_left.iter(app.world()).count(), want.1.len(), "the banner's or the match hand's parts outlived the match");
    // the hand's first frames on the page
    app.update();
    app.update();
    assert!(app.world().get_entity(old).is_err(), "the menu's hand from before the match outlived it");
    let got = (look(&mut app), parts(&mut app));
    assert_eq!(got.0.0, want.0.0, "the hand's joints differ from a fresh hand's");
    assert_eq!(got.0.1, want.0.1, "the hand's turn differs from a fresh hand's");
    assert!(same(&got.0.2, &want.0.2), "the hand's materials differ from a fresh hand's");
    assert_eq!(got.1, want.1, "the hand's meshes, materials, textures or bind poses differ from a fresh hand's");
}
