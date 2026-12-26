//! B651 (ours, by the user's request), every match since 2026-10-23: when live play first starts in a match where
//! Select switches the camera (the close one behind the player or the doubles zoom, `alt_camera.rs`: humans on one
//! team on this machine, offline), a hint over the picture says so, flashing a few times, then goes. B1030: it sits at
//! the top right in the instant replay's □ Replay hint's style (`instant_replay::hints`), just left of □ Replay when
//! that shows, else at its spot; B1050: while the score panel's top block (Sets/Games strip, pills, points) is at the top
//! right, left of it in the same row (under it when there's no room), and there for the rest of the match's flashes.
//! Presentation only: nothing here reaches the sim. Off with the Key Hints setting.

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

/// B1176: the hint is laid out and shown or hidden.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub(super) struct Drawn;

pub fn plugin(app: &mut App) {
    app.init_resource::<Hint>().add_systems(Startup, setup).add_systems(PostUpdate, (new_match, judge, draw.in_set(Drawn).after(super::instant_replay::hints::Drawn)).chain().before(bevy::ui::UiSystems::Layout));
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

/// B1096: the hint may show at all: the Key Hints setting on, and not played by touch (the touch pad's Camera pill is
/// its cue); B1084: a controller pressed on a touch build brings it back (`touch` is the device last used).
fn allowed(setting: bool, touch: bool) -> bool {
    setting && !touch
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
    let touch = legend::by_touch(w.get_resource::<Last>());
    let mut hint = w.resource_mut::<Hint>();
    if switch && live {
        hint.since.get_or_insert(now);
    }
    let on = allowed(super::key_hints::ON.load(std::sync::atomic::Ordering::Relaxed), touch);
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

/// B1183: the devices whose chip the loading screen makes: the one in use and any a player can switch to mid-match (the
/// keyboard and each pad connected; never the touch pad's, as touch shows no hint).
fn devices(last: Last, pads: impl Iterator<Item = Entity>) -> Vec<Last> {
    [last, Last::Keys].into_iter().chain(pads.map(Last::Pad)).filter(|d| *d != Last::Touch).collect()
}

/// A chip's picture and aspect, drawn once per look.
fn chip_art(made: &mut Vec<(String, Handle<Image>, f32)>, images: &mut Assets<Image>, style: Style, it: &Item) -> Option<(Handle<Image>, f32)> {
    let k = format!("{style:?} {it:?}");
    if let Some((_, img, aspect)) = made.iter().find(|(a, ..)| *a == k) {
        return Some((img.clone(), *aspect));
    }
    let (img, aspect) = legend::chip_image(style, it)?;
    made.push((k, images.add(img), aspect));
    made.last().map(|(_, img, aspect)| (img.clone(), *aspect))
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    hint: Res<Hint>,
    last: Res<Last>,
    bind: Option<Res<Bindings>>,
    ask: Option<Res<super::instant_replay::hints::AskSpot>>,
    window: Query<&Window, With<PrimaryWindow>>,
    panel: Query<(&Node, &Visibility), (With<super::panel::Slot>, Without<Root>)>,
    mut dodge: Local<Option<[f32; 4]>>,
    mut root: Query<(Entity, &mut Node, &mut Visibility), With<Root>>,
    mut images: ResMut<Assets<Image>>,
    mut shown: Local<String>,
    mut made: Local<Vec<(String, Handle<Image>, f32)>>,
    loading: Query<(), With<crate::mode::Loading>>,
    pads: Query<Entity, With<Gamepad>>,
) {
    let (Ok(win), Ok((e, mut node, mut vis))) = (window.single(), root.single_mut()) else { return };
    if hint.since.is_none() {
        *dodge = None;
    }
    // B1093: under the match's loading screen, the chips made now; B1183: for the keys and every pad connected, not
    // only the device in use, so one pressed mid-match after starting on touch makes no picture
    if let Some(b) = bind.as_ref().filter(|_| !loading.is_empty()) {
        for dev in devices(*last, pads.iter()) {
            let (style, it) = item(dev, b);
            chip_art(&mut made, &mut images, style, &it);
        }
    }
    let chip = bind.filter(|_| hint.want).map(|b| item(*last, &b));
    vis.set_if_neq(if chip.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some((style, it)) = chip else { return };
    let k = format!("{style:?} {it:?}");
    let Some((img, aspect)) = chip_art(&mut made, &mut images, style, &it) else { return };
    let view = crate::play::widescreen::view_size(win);
    let drop = super::panel::touch_drop(win, crate::play::widescreen::aspect(win));
    let spot = super::instant_replay::hints::top_right(aspect, view, drop, ask.and_then(|a| a.0));
    // B1050: the panel's top-right block while the hint is over it, kept (grown) for the match's later flashes
    let pct = |v: Val| if let Val::Percent(p) = v { Some(p) } else { None };
    let placed = panel.iter().filter(|(_, v)| **v != Visibility::Hidden).filter_map(|(n, _)| Some([pct(n.left)?, pct(n.top)?, pct(n.width)?, pct(n.height)?]));
    if let Some(block) = top_right_block(placed).filter(|b| dodge.is_some() || overlaps(spot, *b)) {
        *dodge = Some(dodge.map_or(block, |d| union(d, block)));
    }
    let rect = clear_of(spot, *dodge, view);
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

/// B1050: the bounds (percent of the window: left, top, width, height) of the panel quads placed in the window's top
/// right quarter and on screen, None when there are none.
fn top_right_block(placed: impl Iterator<Item = [f32; 4]>) -> Option<[f32; 4]> {
    placed.filter(|[l, t, w, h]| l + w / 2.0 > 50.0 && t + h / 2.0 < 50.0 && *l < 100.0 && w * h > 0.0).reduce(union)
}

fn union(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let (l, t) = (a[0].min(b[0]), a[1].min(b[1]));
    [l, t, (a[0] + a[2]).max(b[0] + b[2]) - l, (a[1] + a[3]).max(b[1] + b[3]) - t]
}

fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// B1050: the hint row `rect` moved clear of the panel's top-right `block`: in its own row ending a little left of the
/// block, or, with no room there, at its own right edge just under the block. As is with no block or none in its way.
fn clear_of(rect: [f32; 4], block: Option<[f32; 4]>, view: Vec2) -> [f32; 4] {
    let Some(b) = block.filter(|b| overlaps(rect, *b)) else { return rect };
    // the gap □ Replay's row keeps between its hints
    let chip_h = rect[3] / 100.0 * view.y * 10.0 / 12.0;
    let (gap_x, gap_y) = (chip_h * 0.3 / view.x.max(1.0) * 100.0, chip_h * 0.3 / view.y.max(1.0) * 100.0);
    let left = b[0] - gap_x - rect[2];
    if left > 0.0 {
        [left, rect[1], rect[2], rect[3]]
    } else {
        [rect[0], b[1] + b[3] + gap_y, rect[2], rect[3]]
    }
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

    /// B1096: no camera hint on a touch build; on the desktop the setting decides.
    #[test]
    fn none_on_a_touch_build() {
        assert!(!allowed(true, true));
        assert!(allowed(true, false));
        assert!(!allowed(false, false));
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

    /// B1050: over the panel's top-right block the hint moves left of it in its row, or under it with no room; clear
    /// of it, as is.
    #[test]
    fn keeps_clear_of_the_score_panel() {
        use super::super::instant_replay::hints::top_right;
        for (w, h) in [(960.0, 720.0), (1680.0, 720.0)] {
            let view = Vec2::new(w, h);
            let spot = top_right(5.0, view, 0.0, None);
            // a strip across the top right, and a quad of the left block that doesn't count
            let strip = [spot[0] - 5.0, spot[1] - 2.0, 105.0 - spot[0], spot[3] + 1.0];
            let block = top_right_block([strip, [1.0, 2.0, 30.0, 5.0], [130.0, 2.0, 10.0, 5.0]].into_iter()).unwrap();
            assert_eq!(block, strip);
            let r = clear_of(spot, Some(block), view);
            assert!(!overlaps(r, block) && r[1] == spot[1] && r[3] == spot[3] && r[2] == spot[2] && r[0] > 0.0, "{w}x{h}: {r:?}");
            assert!(block[0] - (r[0] + r[2]) < 2.0, "{w}x{h}: right beside it");
            // no room left of it: under it
            let wide = [0.5, block[1], 99.5, block[3]];
            let r = clear_of(spot, Some(wide), view);
            assert!(!overlaps(r, wide) && r[0] == spot[0] && r[1] > wide[1] + wide[3] && r[1] < 100.0, "{w}x{h}: {r:?}");
            assert_eq!(clear_of(spot, Some([1.0, 60.0, 10.0, 10.0]), view), spot);
            assert_eq!(clear_of(spot, None, view), spot);
        }
        assert_eq!(top_right_block([[1.0, 2.0, 30.0, 5.0]].into_iter()), None);
    }

    /// B1183: started on touch with a controller connected, the loading screen warms the controller's and the keys'
    /// chips, so pressing either mid-match while the hint flashes makes no picture.
    #[test]
    fn touch_start_warms_the_controller_chip() {
        for later in ["pad", "keys"] {
            let mut w = World::new();
            w.insert_resource(Assets::<Image>::default());
            w.insert_resource(Hint::default());
            w.insert_resource(Last::Touch);
            w.insert_resource(Bindings::parse("").0);
            w.spawn((Window::default(), PrimaryWindow));
            w.spawn((Root, Node::default(), Visibility::Hidden));
            let pad = w.spawn(bevy::input::gamepad::Gamepad::default()).id();
            let loading = w.spawn(crate::mode::Loading::default()).id();
            let draw = w.register_system(draw);
            w.run_system(draw).unwrap();
            let warmed = w.resource::<Assets<Image>>().len();
            w.despawn(loading);
            *w.resource_mut::<Last>() = if later == "pad" { Last::Pad(pad) } else { Last::Keys };
            *w.resource_mut::<Hint>() = Hint { since: Some(0.0), want: true };
            w.run_system(draw).unwrap();
            assert_eq!(w.resource::<Assets<Image>>().len(), warmed, "{later}: a chip made mid-match");
            assert!(warmed > 0);
        }
    }
}
