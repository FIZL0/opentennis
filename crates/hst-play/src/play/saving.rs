//! B1069 (ours): the "Saving..." indicator. While the pause menu's Save and Quit is writing the match and leaving it
//! for the main menu, the words "Saving..." sit in the middle of the screen with three dots under them that light up
//! in turn, so the wait never looks like a frozen black screen. Sized from the window's shorter side, so it keeps its
//! own shape at any aspect ratio and resolution. It runs on real time, so it goes on over the pause (game time held)
//! and the loading screen (game time paused) alike: [`animate`] is in the base app, not a mode's.

use bevy::prelude::*;

/// The indicator's root, with when it went up.
#[derive(Component)]
pub struct Saving {
    since: f32,
}

/// One of its dots, 0..3 left to right.
#[derive(Component)]
pub struct Dot(usize);

/// How long each dot stays lit, in seconds.
const STEP: f32 = 0.2;
/// The words' sheet (256×32, `word_label::label`) and the dots' size, in hundredths of the window's shorter side.
const WORDS: [f32; 2] = [40.0, 5.0];
const DOT: f32 = 1.6;
/// A dot's alpha, lit and not.
const LIT: f32 = 1.0;
const DIM: f32 = 0.3;

/// Puts the indicator up, `words` a "Saving..." sheet: over everything under `z`, or on `parent` (a loading screen,
/// [`crate::mode::Loading`]: it goes when that does), its dots in step with an indicator up `since` (real seconds).
pub fn spawn_since(world: &mut World, words: Handle<Image>, parent: Option<Entity>, z: i32, since: f32) -> Entity {
    let root = Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(0.0),
        top: Val::Percent(0.0),
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        row_gap: Val::VMin(1.0),
        ..default()
    };
    let e = world.spawn((Saving { since }, root, Pickable::IGNORE)).id();
    world.spawn((ImageNode::new(words), Node { width: Val::VMin(WORDS[0]), height: Val::VMin(WORDS[1]), ..default() }, ChildOf(e)));
    let row = world.spawn((Node { column_gap: Val::VMin(DOT), ..default() }, ChildOf(e))).id();
    for i in 0..3 {
        let node = Node { width: Val::VMin(DOT), height: Val::VMin(DOT), border_radius: BorderRadius::MAX, ..default() };
        world.spawn((Dot(i), node, BackgroundColor(Color::WHITE.with_alpha(DIM)), ChildOf(row)));
    }
    match parent {
        Some(p) => world.entity_mut(e).insert(ChildOf(p)),
        None => world.entity_mut(e).insert(GlobalZIndex(z)),
    };
    e
}

/// [`spawn_since`] now.
pub fn spawn(world: &mut World, words: Handle<Image>, parent: Option<Entity>, z: i32) -> Entity {
    let since = now(world);
    spawn_since(world, words, parent, z, since)
}

/// Real time, in seconds.
pub fn now(world: &World) -> f32 {
    world.get_resource::<Time<Real>>().map_or(0.0, |t| t.elapsed_secs())
}

/// When an indicator went up (`spawn_since` another in step with it).
pub fn since(world: &World, e: Entity) -> Option<f32> {
    world.get::<Saving>(e).map(|s| s.since)
}

/// The dot lit `t` seconds after the indicator went up.
fn lit(t: f32) -> usize {
    (t.max(0.0) / STEP) as usize % 3
}

/// Lights the dots in turn (base app, real time); one on a loading screen goes as it stops being one (the new mode's
/// start is through).
pub fn animate(
    mut commands: Commands,
    time: Res<Time<Real>>,
    roots: Query<(Entity, &Saving, Option<&ChildOf>)>,
    loading: Query<(), With<crate::mode::Loading>>,
    mut dots: Query<(&Dot, &ChildOf, &mut BackgroundColor)>,
    parents: Query<&ChildOf>,
) {
    for (e, _, cover) in &roots {
        if cover.is_some_and(|c| !loading.contains(c.parent())) {
            commands.entity(e).despawn();
        }
    }
    for (dot, row, mut bg) in &mut dots {
        let Ok((_, root, _)) = parents.get(row.parent()).and_then(|r| roots.get(r.parent())) else { continue };
        let a = if dot.0 == lit(time.elapsed_secs() - root.since) { LIT } else { DIM };
        if bg.0.alpha() != a {
            bg.0 = Color::WHITE.with_alpha(a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The dots light one at a time, left to right, a fifth of a second each, and round again.
    #[test]
    fn saving_dots_take_turns() {
        assert_eq!([0.0, 0.19, 0.2, 0.45, 0.61, 1.0].map(lit), [0, 0, 1, 2, 0, 2]);
    }

    /// Up in a world with real time: three dots, one lit, the words' sheet at its own 8:1 shape.
    #[test]
    fn saving_spawns_words_and_three_dots() {
        let mut app = App::new();
        app.init_resource::<Time<Real>>().add_systems(Update, animate);
        let e = spawn(app.world_mut(), Handle::default(), None, 40);
        app.update();
        let w = app.world_mut();
        assert!(w.get::<Saving>(e).is_some());
        let mut q = w.query::<(&Dot, &BackgroundColor)>();
        let lit: Vec<usize> = q.iter(w).filter(|(_, b)| b.0.alpha() == LIT).map(|(d, _)| d.0).collect();
        assert_eq!((q.iter(w).count(), lit), (3, vec![0]));
        assert_eq!(WORDS[0] / WORDS[1], 8.0);
        assert!(w.get::<GlobalZIndex>(e).is_some());
    }

    /// On a loading screen it sits in the cover (no layer of its own: that would put it under the cover) and goes
    /// once the cover stops being a loading screen.
    #[test]
    fn saving_on_the_cover_goes_with_it() {
        let mut app = App::new();
        app.init_resource::<Time<Real>>().add_systems(Update, animate);
        let cover = app.world_mut().spawn(crate::mode::Loading::default()).id();
        let e = spawn_since(app.world_mut(), Handle::default(), Some(cover), 0, 0.0);
        app.update();
        assert!(app.world().get::<GlobalZIndex>(e).is_none() && app.world().get_entity(e).is_ok());
        app.world_mut().entity_mut(cover).remove::<crate::mode::Loading>();
        app.update();
        assert!(app.world().get_entity(e).is_err());
    }
}
