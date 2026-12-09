//! B651 (ours, by the user's request), every match since 2026-10-23: when live play first starts in a match where
//! Select switches the camera (the close one behind the player or the doubles zoom, `alt_camera.rs`: humans on one
//! team on this machine, offline), a hint over the picture says so, flashing a few times, then goes. B1030: it sits at
//! the top right in the instant replay's □ Replay hint's style (`instant_replay::hints`), just left of □ Replay when
//! that shows, else at its spot. Presentation only: nothing here reaches the sim. Off with the Key Hints setting.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::alt_camera;
use super::controls::{Action, Bindings};
use super::legend::{self, Act, Item, Last, Style};
use super::{Game, Pads, Phase};

/// The flashes: this many, each shown then hidden for these seconds.
const FLASHES: f32 = 4.0;
const ON: f32 = 0.6;
const OFF: f32 = 0.25;

pub fn plugin(app: &mut App) {
    app.init_resource::<Hint>().add_systems(Startup, setup).add_systems(PostUpdate, (new_match, judge, draw.after(super::instant_replay::hints::Drawn)).chain().before(bevy::ui::UiSystems::Layout));
}

#[derive(Resource, Default)]
struct Hint {
    /// When live play first started this match (`Time`'s elapsed seconds).
    since: Option<f32>,
    /// It shows this frame.
    want: bool,
}

/// The hint's root node.
#[derive(Component)]
struct Root;

fn setup(mut commands: Commands) {
    let node = Node { position_type: PositionType::Absolute, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(Val::Percent(50.0)), ..default() };
    commands.spawn((Root, node, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)), GlobalZIndex(29), Visibility::Hidden));
}

/// A new match shows the hint again.
fn new_match(g: Option<Res<Game>>, mut hint: ResMut<Hint>) {
    if g.is_some_and(|g| g.is_added()) {
        hint.since = None;
    }
}

/// Whether the hint shows `t` seconds after live play first started: on, off, on… `FLASHES` times, then never.
fn flashing(t: f32) -> bool {
    (0.0..FLASHES * (ON + OFF)).contains(&t) && t % (ON + OFF) < ON
}

/// Decides this frame's: the switch works and the players can move, within the flashes.
fn judge(w: &mut World) {
    let switch = match (w.get_resource::<Game>(), w.get_resource::<Pads>()) {
        (Some(g), Some(p)) => alt_camera::team(g, p, w.get_resource::<super::netplay::Netplay>()).is_some(),
        _ => false,
    };
    let live = w.get_resource::<Game>().is_some_and(|g| matches!(g.phase, Phase::Serve | Phase::Rally) && !g.instant.replaying)
        && !w.get_resource::<super::cutaway::Director>().is_some_and(|d| d.showing())
        && !super::front_end::paused(w)
        && !super::intro::running(w);
    let now = w.resource::<Time>().elapsed_secs();
    let mut hint = w.resource_mut::<Hint>();
    if switch && live {
        hint.since.get_or_insert(now);
    }
    let on = super::key_hints::ON.load(std::sync::atomic::Ordering::Relaxed);
    hint.want = on && switch && live && hint.since.is_some_and(|s| flashing(now - s));
}

/// The hint's chip for the device last used: the touch pad's SELECT, the keyboard's camera key, a pad's Select.
fn item(last: Last, bind: &Bindings) -> (Style, Item) {
    let keys = |k: Vec<String>| Item { act: Act::Hand, label: "Change camera".into(), keys: k, dim: [false; 2] };
    match last {
        Last::Touch => (Style::Keys, keys(vec!["SELECT".into()])),
        Last::Keys => (Style::Keys, keys(bind.key(Action::Camera).into_iter().collect())),
        Last::Pad(e) => (legend::dev_style(Some(e)), keys(vec![])),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    hint: Res<Hint>,
    last: Res<Last>,
    bind: Option<Res<Bindings>>,
    ask: Option<Res<super::instant_replay::hints::AskSpot>>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut root: Query<(Entity, &mut Node, &mut Visibility), With<Root>>,
    mut images: ResMut<Assets<Image>>,
    mut shown: Local<String>,
    mut art: Local<Option<(String, Handle<Image>, f32)>>,
) {
    let (Ok(win), Ok((e, mut node, mut vis))) = (window.single(), root.single_mut()) else { return };
    let chip = bind.filter(|_| hint.want).map(|b| item(*last, &b));
    vis.set_if_neq(if chip.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some((style, it)) = chip else { return };
    let k = format!("{style:?} {it:?}");
    if art.as_ref().is_none_or(|(a, ..)| *a != k) {
        let Some((img, aspect)) = legend::chip_image(style, &it) else { return };
        *art = Some((k.clone(), images.add(img), aspect));
    }
    let Some((_, img, aspect)) = art.clone() else { return };
    let view = crate::play::widescreen::view_size(win);
    let drop = super::panel::touch_drop(win, crate::play::widescreen::aspect(win));
    let rect = super::instant_replay::hints::top_right(aspect, view, drop, ask.and_then(|a| a.0));
    let key = format!("{k} {rect:?}");
    if *shown == key {
        return;
    }
    *shown = key;
    (node.left, node.top, node.width, node.height) = (Val::Percent(rect[0]), Val::Percent(rect[1]), Val::Percent(rect[2]), Val::Percent(rect[3]));
    // the chip 5/6 of the row's height at its own aspect, as □ Replay's
    let chip_h = rect[3] / 100.0 * view.y * 10.0 / 12.0;
    commands.entity(e).despawn_related::<Children>();
    commands.entity(e).with_children(|p| {
        p.spawn((ImageNode::new(img), Node { width: Val::Px(chip_h * aspect), height: Val::Px(chip_h), flex_shrink: 0.0, ..default() }));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flashes_then_goes() {
        assert!(flashing(0.0) && !flashing(ON + 0.01) && flashing(ON + OFF + 0.01));
        assert_eq!((0..400).filter(|&i| flashing(i as f32 * 0.01) && !flashing(i as f32 * 0.01 - 0.01)).count(), FLASHES as usize);
        assert!(!flashing(FLASHES * (ON + OFF) + 0.1));
    }

    #[test]
    fn chip_per_device() {
        let (b, _) = Bindings::parse("");
        let (s, it) = item(Last::Touch, &b);
        assert_eq!((s, it.keys.as_slice()), (Style::Keys, ["SELECT".to_string()].as_slice()));
        let (s, it) = item(Last::Keys, &b);
        assert_eq!((s, it.keys.as_slice()), (Style::Keys, ["C".to_string()].as_slice()));
        assert!(legend::chip_image(Style::Ps, &item(Last::Pad(Entity::PLACEHOLDER), &b).1).is_some());
    }

    /// B1030: at □ Replay's spot when alone, just left of it in its row when both show, the same height, inside the
    /// window at any aspect.
    #[test]
    fn sits_beside_the_replay_hint() {
        use super::super::instant_replay::hints::top_right;
        for (w, h) in [(640.0, 480.0), (960.0, 720.0), (1680.0, 720.0), (2520.0, 1080.0), (720.0, 1280.0)] {
            let view = Vec2::new(w, h);
            let ask = top_right(3.0, view, 0.0, None);
            let alone = top_right(5.0, view, 0.0, None);
            // alone: □ Replay's right edge, row and height
            assert!((alone[0] + alone[2] - (ask[0] + ask[2])).abs() < 1e-3 && alone[1] == ask[1] && alone[3] == ask[3], "{w}x{h}: {alone:?} {ask:?}");
            let both = top_right(5.0, view, 0.0, Some(ask));
            assert!(both[0] > 0.0 && both[0] + both[2] < ask[0] && ask[0] - (both[0] + both[2]) < 2.0, "{w}x{h}: {both:?} {ask:?}");
            assert!(both[1] == ask[1] && both[3] == ask[3] && (both[2] - alone[2]).abs() < 1e-3, "{w}x{h}");
        }
    }
}
