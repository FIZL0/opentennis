//! B983: the instant replay on screen, as the original shows it, with our own button art. During a replay's serve
//! and rally the original's gold "Replay" marker (the disc's replay-info picture) sits at the top of the screen and a
//! hint at the bottom says ○ skips it, with △ Change Camera before it while △ would start the replay over (B992); after a point, while □ would ask for its replay (`askable`), a hint at the top
//! right says □ replays it. The words are the original's (its key-assign sheet: "Replay", "Skip"); the buttons are
//! drawn for the device last used (`legend::chip_image`): the pad's own face button, the keyboard's bound key, the
//! touch pad's symbol. Placement and timing are from the original's screen (journal `2026-12-08-b983-replay-hints`),
//! pinned for any aspect ratio as the score panel is. Presentation only: nothing here reaches the sim.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use hst_data::{iso::Iso, xb::Archive};

use super::super::controls::{Action, Bindings};
use super::super::legend::{self, Act, Item, Last, Style};
use super::super::widescreen::{self, Anchor};
use super::super::{Game, Phase};

/// The marker on the 640×448 screen: the 128×32 picture 1:1, centred across, at the top.
const MARKER: [f32; 4] = [256.0, 16.0, 128.0, 32.0];
/// Where each hint's row ends on the right, its top and its height (640×448): □ Replay beside the score panel's
/// Sets/Games strip, ○ Skip under the court.
const ASK: [f32; 3] = [568.0, 25.0, 20.0];
const SKIP: [f32; 3] = [543.0, 408.0, 20.0];
/// The marker's picture in INPANE.
const MARKER_ART: &str = "/i_replayinfo_01.tm2";
/// B983a1: the marker's pulse, in match ticks (it steps once a tick, so it holds through slow motion's in-between
/// frames as the original's does): a 31-tick cycle, measured on the original (journal
/// `2026-12-08-b983a1-replay-marker-pulse`).
const PULSE: u32 = 31;
/// Ticks into the replay (from the serve's set-up) the first fade out starts.
const PULSE_FIRST_FADE: u32 = 16;
/// The cycle's parts from the start of a fade out: fading out (its last tick at nothing), one more tick at nothing,
/// fading in (the rest is full): gone two ticks in all.
const PULSE_FADE_OUT: u32 = 15;
const PULSE_GONE: u32 = 1;
const PULSE_FADE_IN: u32 = 5;

pub fn plugin(app: &mut App) {
    app.init_resource::<Now>().init_resource::<AskSpot>().add_systems(Startup, setup).add_systems(PostUpdate, (judge, draw.in_set(Drawn), pulse).chain().before(bevy::ui::UiSystems::Layout))
        .add_systems(Update, tap.after(super::super::read_input));
}

/// The pieces' root nodes.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Piece {
    Marker,
    Ask,
    Skip,
    Camera,
}

/// What shows this frame.
#[derive(Resource, Clone, Copy, PartialEq, Default, Debug)]
struct Now(Shown);

#[derive(Clone, Copy, PartialEq, Default, Debug)]
struct Shown {
    marker: bool,
    ask: bool,
    skip: bool,
    camera: bool,
}

/// What shows: the marker and the skip hint through a replay's serve and rally, the change-camera hint with them
/// while △ would start it over (`restartable`), the ask hint while □ would ask for a replay (`askable`); nothing
/// while paused.
fn shown(replaying: bool, phase: &Phase, askable: bool, restartable: bool, paused: bool) -> Shown {
    if paused {
        return Shown::default();
    }
    let playing = replaying && matches!(phase, Phase::Serve | Phase::Rally);
    Shown { marker: playing, ask: askable, skip: playing, camera: playing && restartable }
}

/// B1096: played by touch, none of the button chips show (the touch pad's Replay button and Camera pill are the cue);
/// the gold marker still shows. B1084: `touch` is the device last used, so a controller on a phone gets its chips.
fn on_build(s: Shown, touch: bool) -> Shown {
    if touch { Shown { marker: s.marker, ..Shown::default() } } else { s }
}

/// Decides this frame's (the pause menu needs the whole world).
fn judge(w: &mut World) {
    let paused = super::super::front_end::paused(w);
    let online = w.get_resource::<super::super::netplay::Netplay>().is_some();
    let rules = w.get_resource::<crate::replay_choice::Choice>().copied();
    let now = w.get_resource::<Game>().map_or_else(Shown::default, |g| {
        shown(g.instant.replaying, &g.phase, super::askable(g, rules.as_ref(), online), super::restartable(g, online), paused)
    });
    let touch = legend::by_touch(w.get_resource::<Last>());
    w.resource_mut::<Now>().set_if_neq(Now(on_build(now, touch)));
}

/// A hint's chip for the device last used: `action`'s pad button in the pad's art (the touch pad draws PlayStation
/// symbols), or its bound key; None without a button or key for it.
fn chip(last: Last, bind: &Bindings, action: Action, label: &str) -> Option<(Style, Item)> {
    use GamepadButton as B;
    let item = |act: Act, keys: Vec<String>| Item { act, label: label.into(), keys, dim: [false; 2] };
    let style = match last {
        Last::Keys => return bind.key(action).map(|k| (Style::Keys, item(Act::Key, vec![k]))),
        Last::Touch => Style::Ps,
        Last::Pad(e) => legend::dev_style(Some(e)),
    };
    // the face button the action is on, as the legend names them (the ✕/○ swap is already in the bindings)
    let act = [(B::South, Act::Ok), (B::East, Act::Back), (B::West, Act::Page), (B::North, Act::Card)].into_iter().find(|(b, _)| bind.pad_action(*b) == Some(action))?.1;
    Some((style, item(act, vec![])))
}

/// B1030: the hints are laid out (□ Replay's `AskSpot` is this frame's).
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub(in crate::play) struct Drawn;

/// B1030: where □ Replay's row is this frame (percent of the window: left, top, width, height), None while it's
/// hidden, so another top-right hint (the change-camera hint, `camera_hint`) can sit beside it.
#[derive(Resource, Clone, Copy, PartialEq, Default, Debug)]
pub(in crate::play) struct AskSpot(pub Option<[f32; 4]>);

/// B1030: the place of another top-right hint whose chip has `aspect`, in □ Replay's style: just left of □ Replay
/// when that shows (`ask`), else at □ Replay's own spot (pinned to the right edge, clear of the touch pad's shoulder
/// row by `drop`).
pub(in crate::play) fn top_right(aspect: f32, view: Vec2, drop: f32, ask: Option<[f32; 4]>) -> [f32; 4] {
    ask.map_or_else(|| hint_rect(ASK, aspect, view, Anchor::Sides, drop), |next| left_of(next, aspect, view))
}

/// The marker's picture, read once from the disc.
#[derive(Resource)]
struct Art(Handle<Image>);

fn setup(mut commands: Commands, args: Option<Res<crate::Args>>, mut images: ResMut<Assets<Image>>) {
    for piece in [Piece::Marker, Piece::Ask, Piece::Skip, Piece::Camera] {
        let mut node = Node { position_type: PositionType::Absolute, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
        let bg = if piece == Piece::Marker {
            Color::NONE
        } else {
            node.border_radius = BorderRadius::all(Val::Percent(50.0));
            Color::srgba(0.0, 0.0, 0.0, 0.6)
        };
        commands.spawn((piece, node, BackgroundColor(bg), GlobalZIndex(29), Visibility::Hidden));
    }
    let Some(args) = args else { return };
    let art = Iso::open(&args.iso).ok().and_then(|mut iso| iso.read("AZUMA/INPANE/INPANE.XB0").ok()).and_then(|data| {
        let arc = Archive::parse(&data).ok()?;
        let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().replace('\\', "/").ends_with(MARKER_ART))?;
        Some(super::super::menu_art::image(&mut images, &arc.read(e).ok()?, MARKER_ART))
    });
    if let Some(h) = art {
        commands.insert_resource(Art(h));
    }
}

/// A hint row's place (percent of the window: left, top, width, height) for a chip of `aspect` ending at `right`
/// (640×448), pinned by `anchor`, its top half lowered by `drop` (the touch pad's shoulder row).
fn hint_rect([right, y, h]: [f32; 3], aspect: f32, view: Vec2, anchor: Anchor, drop: f32) -> [f32; 4] {
    let win_aspect = view.x / view.y.max(1.0);
    // □ Replay clears the touch pad's shoulder row; ○ Skip rides the 4:3 screen as the marker does
    let (top, height) = if anchor == Anchor::Sides { super::super::panel::vplace_clear(y, h, win_aspect, drop) } else { widescreen::vplace(y, h, win_aspect, anchor) };
    // the chip 5/6 of the row's height at its own aspect, a little room either side
    let chip_h = height / 100.0 * view.y * 10.0 / 12.0;
    let bar_w = (chip_h * aspect + chip_h * 0.8) / view.x * 100.0;
    let (r_left, _) = widescreen::place(right, 0.0, widescreen::share(win_aspect), anchor);
    [r_left - bar_w, top, bar_w, height]
}

/// B992: a chip of `aspect` in the same row as `next` (a hint rect), ending a little left of it.
fn left_of(next: [f32; 4], aspect: f32, view: Vec2) -> [f32; 4] {
    let chip_h = next[3] / 100.0 * view.y * 10.0 / 12.0;
    let bar_w = (chip_h * aspect + chip_h * 0.8) / view.x * 100.0;
    let gap = chip_h * 0.3 / view.x * 100.0;
    [next[0] - gap - bar_w, next[1], bar_w, next[3]]
}

/// B1093a: the devices a player can switch to mid-match: the keyboard, the touch pad and each pad connected.
fn devices(pads: impl Iterator<Item = Entity>) -> Vec<Last> {
    [Last::Keys, Last::Touch].into_iter().chain(pads.map(Last::Pad)).collect()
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
    last: Res<Last>,
    bind: Option<Res<Bindings>>,
    now: Res<Now>,
    art: Option<Res<Art>>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut pieces: Query<(Entity, &Piece, &mut Node, &mut Visibility)>,
    mut images: ResMut<Assets<Image>>,
    mut made: Local<Vec<(String, Handle<Image>, f32)>>,
    mut laid: Local<[String; 4]>,
    mut rects: Local<[[f32; 4]; 4]>,
    mut spot: ResMut<AskSpot>,
    loading: Query<(), With<crate::mode::Loading>>,
    pads: Query<Entity, With<Gamepad>>,
) {
    let (Ok(win), Some(bind)) = (window.single(), bind) else { return };
    // B1093: under the match's loading screen, the chips' pictures made now; B1093a: for every device a player can
    // switch to mid-match, not only the one in use, so the first replay after a switch makes no picture
    // B1084: on a touch build only with a controller here (its chips show once it's pressed)
    if !loading.is_empty() && (*last != Last::Touch || !pads.is_empty()) {
        for dev in devices(pads.iter()) {
            for (action, label) in [(Action::Replay, "Replay"), (Action::Cut, "Skip"), (Action::Lob, "Change Camera")] {
                if let Some((style, it)) = chip(dev, &bind, action, label) {
                    chip_art(&mut made, &mut images, style, &it);
                }
            }
        }
    }
    let now = now.0;
    let view = widescreen::view_size(win);
    let win_aspect = widescreen::aspect(win);
    let drop = super::super::panel::touch_drop(win, win_aspect);
    for (e, piece, mut node, mut vis) in &mut pieces {
        let i = *piece as usize;
        let on = match piece {
            Piece::Marker => now.marker && art.is_some(),
            Piece::Ask => now.ask,
            Piece::Skip => now.skip,
            Piece::Camera => now.camera,
        };
        let content = match piece {
            Piece::Marker => None,
            Piece::Ask => chip(*last, &bind, Action::Replay, "Replay"),
            Piece::Skip => chip(*last, &bind, Action::Cut, "Skip"),
            Piece::Camera => chip(*last, &bind, Action::Lob, "Change Camera"),
        };
        // the change-camera chip goes beside the skip chip, so not without it
        let skip = (*piece == Piece::Camera).then(|| chip(*last, &bind, Action::Cut, "Skip")).flatten();
        let on = on && (*piece == Piece::Marker || content.is_some()) && (*piece != Piece::Camera || skip.is_some());
        vis.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
        if *piece == Piece::Ask && !on {
            spot.set_if_neq(AskSpot(None));
        }
        if !on {
            continue;
        }
        let key = format!("{content:?} {skip:?} {view} {drop}");
        if laid[i] == key {
            if *piece == Piece::Ask {
                spot.set_if_neq(AskSpot(Some(rects[i])));
            }
            continue;
        }
        let (rect, child) = match (piece, content) {
            (Piece::Marker, _) => {
                let [x, y, w, h] = MARKER;
                let (left, width) = widescreen::place(x, w, widescreen::share(win_aspect), Anchor::Top);
                let (top, height) = widescreen::vplace(y, h, win_aspect, Anchor::Top);
                let img = art.as_ref().map(|a| a.0.clone()).unwrap_or_default();
                ([left, top, width, height], (img, Val::Percent(100.0), Val::Percent(100.0)))
            }
            (_, Some((style, it))) => {
                let Some((img, aspect)) = chip_art(&mut made, &mut images, style, &it) else { continue };
                let r = match piece {
                    Piece::Ask => hint_rect(ASK, aspect, view, Anchor::Sides, drop),
                    Piece::Camera => {
                        let Some((s_style, s_it)) = &skip else { continue };
                        let Some((_, s_aspect)) = chip_art(&mut made, &mut images, *s_style, s_it) else { continue };
                        left_of(hint_rect(SKIP, s_aspect, view, Anchor::Top, drop), aspect, view)
                    }
                    _ => hint_rect(SKIP, aspect, view, Anchor::Top, drop),
                };
                let chip_h = r[3] / 100.0 * view.y * 10.0 / 12.0;
                (r, (img, Val::Px(chip_h * aspect), Val::Px(chip_h)))
            }
            _ => continue,
        };
        (node.left, node.top, node.width, node.height) = (Val::Percent(rect[0]), Val::Percent(rect[1]), Val::Percent(rect[2]), Val::Percent(rect[3]));
        // laid only once it's placed, so a failed chip tries again and □ Replay's spot is never a stale one
        (laid[i], rects[i]) = (key, rect);
        if *piece == Piece::Ask {
            spot.set_if_neq(AskSpot(Some(rect)));
        }
        commands.entity(e).despawn_related::<Children>();
        let (img, w, h) = child;
        commands.entity(e).with_children(|p| {
            p.spawn((ImageNode::new(img), Node { width: w, height: h, flex_shrink: 0.0, ..default() }));
        });
    }
}

/// B1008: a click on a shown chip is its button, for a desktop mouse (a phone's finger has the touch pad's own
/// labelled buttons, which may lie under the chips): Replay's □, Skip's ○, Change Camera's △, latched into the keyboard's slot (else the first human
/// seat's) as `read_input` latches those buttons, so it does just what the button does.
fn tap(
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    window: Query<&Window, With<PrimaryWindow>>,
    pieces: Query<(&Piece, &Node, &Visibility)>,
    slots: Option<Res<super::super::controls::PadSlots>>,
    mut pads: ResMut<super::super::Pads>,
) {
    let Ok(win) = window.single() else { return };
    if !mouse.is_some_and(|m| m.just_pressed(MouseButton::Left)) {
        return;
    }
    let Some(at) = win.cursor_position() else { return };
    let pct = |v: Val| if let Val::Percent(p) = v { p } else { 0.0 };
    let chips: Vec<(Piece, [f32; 4])> = pieces
        .iter()
        .filter(|(p, _, v)| **p != Piece::Marker && **v != Visibility::Hidden)
        .map(|(p, n, _)| (*p, [pct(n.left), pct(n.top), pct(n.width), pct(n.height)]))
        .collect();
    let size = Vec2::new(win.width(), win.height()).max(Vec2::ONE);
    let slot = tap_slot(slots.and_then(|s| s.keys()), pads.seats);
    if let Some(piece) = chip_at(&chips, at / size * 100.0) {
        latch(&mut pads.slots[slot], piece);
    }
}

/// The chip (of `chips`: each with its place, percent of the window) at `at` (percent of the window), the last laid
/// on top.
fn chip_at(chips: &[(Piece, [f32; 4])], at: Vec2) -> Option<Piece> {
    chips.iter().rev().find(|(_, [x, y, w, h])| at.x >= *x && at.x < x + w && at.y >= *y && at.y < y + h).map(|c| c.0)
}

/// The slot a chip's press goes to: the keyboard's (`keys`) where it's a human seat, else the first human seat.
fn tap_slot(keys: Option<usize>, seats: Option<[bool; 4]>) -> usize {
    let human = |i: usize| seats.is_none_or(|s| s[i]);
    keys.filter(|k| *k < 4 && human(*k)).or_else(|| (0..4).find(|i| human(*i))).unwrap_or(0)
}

/// A chip's button latched into a slot: □ as the replay request, ○ and △ as their shot kinds.
fn latch(s: &mut super::super::SlotPad, piece: Piece) {
    use hst_sim::shot::kind;
    match piece {
        Piece::Ask => s.serve = true,
        Piece::Skip => s.shot = Some(kind::SLICE),
        Piece::Camera => s.shot = Some(kind::LOB),
        Piece::Marker => {}
    }
}

/// B983a1: the marker's opacity `ticks` match ticks into the replay: it fades in from nothing at the start, stays full,
/// fades out linearly to nothing, stays gone two ticks and fades in again, every `PULSE` ticks.
fn pulse_alpha(ticks: u32) -> f32 {
    let n = (ticks + PULSE - PULSE_FIRST_FADE % PULSE) % PULSE;
    let fade_in = PULSE_FADE_OUT + PULSE_GONE;
    if n <= PULSE_FADE_OUT {
        1.0 - n as f32 / PULSE_FADE_OUT as f32
    } else if n <= fade_in {
        0.0
    } else {
        ((n - fade_in) as f32 / PULSE_FADE_IN as f32).min(1.0)
    }
}

/// B983a1: the shown marker's picture at this tick's opacity.
fn pulse(g: Option<Res<Game>>, markers: Query<(&Piece, &Children)>, mut images: Query<&mut ImageNode>) {
    let Some(g) = g else { return };
    let alpha = pulse_alpha(g.instant.ticks.max(0) as u32);
    for (piece, children) in &markers {
        if *piece != Piece::Marker {
            continue;
        }
        for c in children {
            if let Ok(mut img) = images.get_mut(*c)
                && img.color.alpha() != alpha
            {
                img.color.set_alpha(alpha);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B1008: the system end to end: a left click on the shown Skip chip latches ○'s shot kind in the keyboard's
    /// slot; the hidden Ask chip under the same point, and a click off every chip, latch nothing.
    #[test]
    fn a_click_on_the_skip_chip_skips() {
        use bevy::ecs::system::RunSystemOnce;
        let run = |at: Vec2| {
            let mut w = World::new();
            let mut mouse = ButtonInput::<MouseButton>::default();
            mouse.press(MouseButton::Left);
            w.insert_resource(mouse);
            w.insert_resource(super::super::super::Pads::default());
            let mut win = Window::default();
            win.resolution.set(1000.0, 500.0);
            win.set_cursor_position(Some(at));
            w.spawn((win, PrimaryWindow));
            let node = |l, t| Node { left: Val::Percent(l), top: Val::Percent(t), width: Val::Percent(10.0), height: Val::Percent(5.0), ..default() };
            w.spawn((Piece::Skip, node(80.0, 90.0), Visibility::Inherited));
            w.spawn((Piece::Ask, node(10.0, 10.0), Visibility::Hidden));
            w.run_system_once(tap).unwrap();
            w.resource::<super::super::super::Pads>().slots.map(|s| (s.shot, s.serve))
        };
        let slots = run(Vec2::new(850.0, 460.0));
        assert_eq!(slots[0], (Some(hst_sim::shot::kind::SLICE), false));
        assert_eq!(run(Vec2::new(150.0, 60.0)), [(None, false); 4]);
        assert_eq!(run(Vec2::new(500.0, 250.0)), [(None, false); 4]);
    }

    /// B1008: a tap finds the chip under it and latches that chip's button, as `read_input` latches it.
    #[test]
    fn a_tapped_chip_is_its_button() {
        let chips = [(Piece::Ask, [80.0, 5.0, 10.0, 5.0]), (Piece::Camera, [60.0, 90.0, 15.0, 5.0]), (Piece::Skip, [76.0, 90.0, 9.0, 5.0])];
        assert_eq!(chip_at(&chips, Vec2::new(85.0, 7.0)), Some(Piece::Ask));
        assert_eq!(chip_at(&chips, Vec2::new(70.0, 92.0)), Some(Piece::Camera));
        assert_eq!(chip_at(&chips, Vec2::new(80.0, 92.0)), Some(Piece::Skip));
        assert_eq!(chip_at(&chips, Vec2::new(50.0, 50.0)), None);
        // the same kinds the keyboard's and pads' Cut and Lob latch (`read_input`), which the replay reads as ○ and △
        let mut s = super::super::super::SlotPad::default();
        latch(&mut s, Piece::Skip);
        assert_eq!(s.shot, Some(hst_sim::shot::kind::SLICE));
        assert_eq!(hst_sim::shot::kind::SLICE, 1);
        latch(&mut s, Piece::Camera);
        assert_eq!(s.shot, Some(hst_sim::shot::kind::LOB));
        assert_eq!(hst_sim::shot::kind::LOB, 3);
        latch(&mut s, Piece::Ask);
        assert!(s.serve);
        // the keyboard's seat, else the first human one
        assert_eq!(tap_slot(Some(1), None), 1);
        assert_eq!(tap_slot(Some(0), Some([false, false, true, false])), 2);
        assert_eq!(tap_slot(None, Some([false, true, false, false])), 1);
    }

    /// The marker and ○ Skip through a replay's serve and rally only; □ Replay while it would ask; nothing paused.
    #[test]
    fn shows_as_the_original() {
        let on = |m, a, s| Shown { marker: m, ask: a, skip: s, camera: false };
        assert_eq!(shown(true, &Phase::Serve, false, false, false), on(true, false, true));
        assert_eq!(shown(true, &Phase::Rally, false, false, false), on(true, false, true));
        assert_eq!(shown(false, &Phase::Rally, false, false, false), on(false, false, false), "live play");
        assert_eq!(shown(true, &Phase::Post, false, false, false), on(false, false, false), "the replay's point call");
        assert_eq!(shown(false, &Phase::Post, true, false, false), on(false, true, false), "after the point");
        assert_eq!(shown(true, &Phase::Rally, true, true, true), Shown::default(), "paused");
        // B992: △ Change Camera beside ○ Skip while △ would start the replay over
        assert_eq!(shown(true, &Phase::Rally, false, true, false), Shown { camera: true, ..on(true, false, true) });
        assert_eq!(shown(false, &Phase::Rally, false, true, false), on(false, false, false), "not in live play");
    }

    /// B1096: a touch build draws no Replay, Skip or Change Camera chip, wherever they'd show; the marker stays.
    #[test]
    fn a_touch_build_draws_no_chips() {
        let all = Shown { marker: true, ask: true, skip: true, camera: true };
        assert_eq!(on_build(all, true), Shown { marker: true, ..Shown::default() });
        assert_eq!(on_build(shown(false, &Phase::Post, true, false, false), true), Shown::default(), "□ Replay after the point");
        assert_eq!(on_build(all, false), all, "desktop unchanged");
    }

    /// B983a1: the marker pulses as the original's: in from nothing over the replay's first ticks, full until tick
    /// 16, out to nothing over 15 ticks, gone two, in over 5, full, every 31 ticks; in slow motion it steps per tick.
    #[test]
    fn marker_pulses_as_the_original() {
        let a: Vec<f32> = (0..PULSE * 2).map(pulse_alpha).collect();
        assert_eq!((a[0], a[1]), (0.0, 0.0), "starts gone");
        assert!((a[2] - 0.2).abs() < 1e-6 && (a[4] - 0.6).abs() < 1e-6, "fades in a fifth a tick");
        assert!(a[6..=16].iter().all(|&x| x == 1.0), "full until the fade");
        for k in 0..=15 {
            assert!((a[16 + k] - (1.0 - k as f32 / 15.0)).abs() < 1e-6, "fades out a fifteenth a tick");
        }
        assert_eq!((a[31], a[32]), (0.0, 0.0));
        assert!(a[37..=47].iter().all(|&x| x == 1.0), "the next cycle's full part");
        for t in 0..PULSE * 3 {
            assert_eq!(pulse_alpha(t), pulse_alpha(t + PULSE), "a 31-tick period");
        }
        // the slow-motion reads on the original: 0.2, 0.13, 0.07, 0, 0, 0.2 on six ticks in a row
        let s: Vec<f32> = (28..34).map(pulse_alpha).collect();
        assert!(s.iter().zip([0.2, 0.133, 0.067, 0.0, 0.0, 0.2]).all(|(x, y)| (x - y).abs() < 0.01), "{s:?}");
    }

    /// Each device's button: the bound key on the keyboard, PlayStation symbols on the touch pad, the pad's own face
    /// button for the action (○ slices by default, following a rebind).
    #[test]
    fn chips_follow_the_device_and_bindings() {
        let bind = Bindings::default();
        let (st, it) = chip(Last::Keys, &bind, Action::Replay, "Replay").unwrap();
        assert_eq!((st, it.act, it.keys.as_slice(), it.label.as_str()), (Style::Keys, Act::Key, &["Space".to_string()][..], "Replay"));
        let (st, it) = chip(Last::Touch, &bind, Action::Replay, "Replay").unwrap();
        assert_eq!((st, it.act), (Style::Ps, Act::Page));
        let (st, it) = chip(Last::Touch, &bind, Action::Cut, "Skip").unwrap();
        assert_eq!((st, it.act), (Style::Ps, Act::Back));
        let (st, it) = chip(Last::Touch, &bind, Action::Lob, "Change Camera").unwrap();
        assert_eq!((st, it.act, it.label.as_str()), (Style::Ps, Act::Card, "Change Camera"));
        let (b, _) = Bindings::parse("slice = PadNorth\n");
        assert_eq!(chip(Last::Touch, &b, Action::Cut, "Skip").map(|c| c.1.act), Some(Act::Card));
    }

    /// The hints keep their right edge where the original has it: on the 4:3 screen at 4:3, □ Replay pinned to the
    /// right edge and ○ Skip on the centred screen when wider, the same height at any width, inside the window.
    #[test]
    fn hints_lay_out_at_any_aspect() {
        for (w, h) in [(640.0, 480.0), (1280.0, 720.0), (2520.0, 1080.0), (720.0, 1280.0)] {
            let view = Vec2::new(w, h);
            let a = w / h;
            let ask = hint_rect(ASK, 4.0, view, Anchor::Sides, 0.0);
            let skip = hint_rect(SKIP, 4.0, view, Anchor::Top, 0.0);
            for r in [ask, skip] {
                assert!(r[0] > 0.0 && r[0] + r[2] < 100.0 && r[1] > 0.0 && r[1] + r[3] < 100.0, "{w}x{h}: {r:?}");
                // uniform scale: the row's pixel height follows the 4:3 screen's, never stretched
                let px = r[3] / 100.0 * h;
                let screen_h = if a >= 4.0 / 3.0 { h } else { w * 0.75 };
                assert!((px - 20.0 / 448.0 * screen_h).abs() < 0.5, "{w}x{h}: {px}");
            }
            let ask_right = (ask[0] + ask[2]) / 100.0 * w;
            assert!((ask_right - (w - 72.0 / 640.0 * w * widescreen::share(a))).abs() < 0.5, "pinned right {w}x{h}");
            // B992: △ Change Camera in ○ Skip's row, just left of it
            let cam = left_of(skip, 9.0, view);
            assert!(cam[0] > 0.0 && cam[0] + cam[2] < skip[0] && skip[0] - (cam[0] + cam[2]) < 2.0 && cam[1] == skip[1] && cam[3] == skip[3], "{w}x{h}: {cam:?}");
            let skip_right = (skip[0] + skip[2]) / 100.0 * w;
            let screen_w = w * widescreen::share(a);
            assert!((skip_right - ((w - screen_w) / 2.0 + 543.0 / 640.0 * screen_w)).abs() < 0.5, "centred {w}x{h}");
        }
    }
}

#[cfg(test)]
#[path = "hints_devices_tests.rs"]
mod devices_tests;
