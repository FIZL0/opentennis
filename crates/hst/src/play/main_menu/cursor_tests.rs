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
    app.insert_resource(Args {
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
    });
    app.init_resource::<Rebuilt>();
    app.add_systems(Startup, setup).add_systems(Update, (follow_page, tick, count).chain());
    app.update();
    assert!(app.world().contains_resource::<Cursor>(), "no hand made from the disc");
    Some(app)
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

/// The hand left the screen (a match started), the match was quit during its intro and left the hand spoiled: the page
/// it comes back on shows it as before the match, posed at the wag's first frame, turned, its materials as set up and
/// its skins rebuilt. Needs the ISO at the repository root, skipped without.
#[test]
fn hand_look_comes_back_after_a_match_left_early() {
    let Some(mut app) = app() else { return };
    let quad = show(&mut app);
    app.update();
    let before = look(&mut app);
    let parts = app.world_mut().query::<&SkinnedMesh>().iter(app.world()).count();
    assert_eq!(app.world().resource::<Rebuilt>().0, parts, "a fresh hand's skins weren't rebuilt");
    app.world_mut().despawn(quad);
    app.update();
    spoil(&mut app);
    app.update();
    show(&mut app);
    app.update();
    let after = look(&mut app);
    assert_eq!(after.0, before.0, "the hand's joints aren't back at the wag's first frame");
    assert_eq!(after.1, before.1, "the hand's turn isn't back");
    assert!(same(&after.2, &before.2), "the hand's materials aren't back: {:?}", after.2.iter().map(|m| (m.unlit, m.alpha_mode, m.base_color)).collect::<Vec<_>>());
    assert!(app.world().resource::<Rebuilt>().0 > 0, "the hand's skins weren't rebuilt");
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
    assert_eq!(after.0, before.0);
    assert_eq!(after.1, before.1);
    assert!(same(&after.2, &before.2));
    assert!(app.world().resource::<Rebuilt>().0 > 0);
}
