//! M98: a clean picture for screenshots (ours, not the original's): with the HUD off (`--no-hud`, or F10 toggles it
//! when launched with `--hud-key`)
//! the match draws no UI at all (score panel, pop-ups, hints, name tags, the pause and result screens) and none of
//! the pieces in the scene (timing balloons, the "!"/"..."/sweat/swirl/skull pop-ups, the 1P..4P/COM markers, the umpire's calls and the GAME START/SET banners); the court, players, ball and effects draw as
//! ever. Drawing only: nothing here reaches the sim.

use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// The HUD is off (`--no-hud`; F10 flips it when [`KEY`] is on).
pub static OFF: AtomicBool = AtomicBool::new(false);
/// F10 toggles the HUD (`--hud-key`, or a scripted F10 in `HST_KEYS`): off by default, so a stray F10 can't hide it
/// in a normal game (B505).
pub static KEY: AtomicBool = AtomicBool::new(false);

pub fn plugin(app: &mut App) {
    // B1176: after the hints that show their roots each frame in `PostUpdate` too
    let hide = hide.after(instant_replay::hints::Drawn).after(camera_hint::Drawn).after(legend::draw);
    app.add_systems(PostUpdate, (toggle, hide, hide_calls).chain().before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate));
}

fn toggle(keys: Option<Res<ButtonInput<KeyCode>>>) {
    if KEY.load(Ordering::Relaxed) && keys.is_some_and(|k| k.just_pressed(KeyCode::F10)) {
        OFF.fetch_xor(true, Ordering::Relaxed);
    }
}

/// The pieces in the scene over the players' heads (and the umpire's call space).
pub(super) type Heads = Or<(With<BalloonView>, With<surprise::View>, With<markers::Marker>, With<name_tags::Tag>, With<popups::OnCallCamera>)>;

/// Every UI root and every head piece hidden after the HUD's own systems have set them, each frame while it's off.
/// A root's own setting is kept (the last one before it was hidden) and put back when the HUD comes back on.
#[allow(clippy::type_complexity)]
fn hide(
    mut ui: Query<(Entity, &mut Visibility), (With<Node>, Without<ChildOf>)>,
    mut heads: Query<&mut Visibility, (Heads, Without<Node>)>,
    mut kept: Local<bevy::platform::collections::HashMap<Entity, Visibility>>,
    game: Option<Res<Game>>,
) {
    // only in a match: the menus always show
    if OFF.load(Ordering::Relaxed) && game.is_some() {
        for (e, mut v) in &mut ui {
            if *v != Visibility::Hidden {
                kept.insert(e, *v);
                *v = Visibility::Hidden;
            }
        }
        for mut v in &mut heads {
            v.set_if_neq(Visibility::Hidden);
        }
    } else {
        for (e, was) in kept.drain() {
            if let Ok((_, mut v)) = ui.get_mut(e) {
                *v = was;
            }
        }
    }
}

/// The umpire's calls: their roots are set shown each frame (`effects::pose`), which a hidden parent doesn't override.
fn hide_calls(calls: Option<Res<popups::Calls>>, game: Option<Res<Game>>, mut q: Query<&mut Visibility, Without<Node>>) {
    if let Some(calls) = calls
        && OFF.load(Ordering::Relaxed)
        && game.is_some()
    {
        for e in calls.roots() {
            if let Ok(mut v) = q.get_mut(e) {
                v.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B505: without `--hud-key`, F10 leaves the HUD on.
    #[test]
    fn f10_does_nothing_without_the_hud_key() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>().add_systems(Update, toggle);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::F10);
        app.update();
        assert!(!KEY.load(Ordering::Relaxed) && !OFF.load(Ordering::Relaxed));
    }

    /// B1176: the HUD goes off after the pieces that show themselves each frame in `PostUpdate` (the replay hints'
    /// chips, the camera hint, the key legend), or they come back on over it.
    #[test]
    fn hides_after_the_hints_are_drawn() {
        let sorted = |plugins: [fn(&mut App); 2], draw: &str| {
            let mut app = App::new();
            plugins.iter().for_each(|p| p(&mut app));
            let mut s = app.world_mut().resource_mut::<Schedules>().remove(PostUpdate).unwrap();
            s.initialize(app.world_mut()).unwrap();
            let names: Vec<String> = s.systems().unwrap().map(|(_, s)| s.name().to_string()).collect();
            let at = |n: &str| names.iter().position(|s| s.ends_with(n)).unwrap_or_else(|| panic!("no {n} in {names:?}"));
            at(draw) < at("no_hud::hide")
        };
        // added either way round, so only an ordering puts it after the other
        let after = |other: fn(&mut App), draw: &str| sorted([plugin, other], draw) && sorted([other, plugin], draw);
        let hints = [
            after(instant_replay::hints::plugin, "hints::draw"),
            after(camera_hint::plugin, "camera_hint::draw"),
            after(legend::plugin, "legend::draw"),
        ];
        assert_eq!(hints, [true; 3], "the replay chips, the camera hint, the key legend");
    }
}
