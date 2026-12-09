//! F123: the Hint Viewer, Settings › Gameplay › Loading Hints: the disc's loading hints (`loading::hint_picture`, the
//! same pictures and texture-pack replacements the loading screen shows) one at a time on the loading screen's white
//! pane, over the Settings page, with a court's picture behind it as on the loading screen. Left / right page through
//! them, wrapping (keys, the d-pad or stick, L1 / R1, a click or tap on the window's left or right half, a swipe);
//! "n / 38" sits under the pane; Back (○, Esc, a right click, the Back pill, a phone's back gesture) returns to
//! Settings. Every hint shows, seen or not, and nothing is marked seen. The pane is the loading screen's centred 4:3
//! screen, so it scales uniformly at any aspect.
//!
//! While it's open the menu's own step hears nothing (`step_sys`'s `viewing`); [`drive`] runs after it and hears
//! nothing the frame it opens, so the press, click or tap that opens it doesn't also turn a page, and Back here never
//! reaches the Settings page under it.

use super::{Art, Bindings, Sound, controls::Action};
use crate::loading::{self, HINT_COUNT};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static OPEN: AtomicBool = AtomicBool::new(false);
/// The hint on show, 0-based.
static AT: AtomicUsize = AtomicUsize::new(0);

/// Opens the viewer on the first hint.
pub(super) fn open() {
    AT.store(0, Ordering::Relaxed);
    OPEN.store(true, Ordering::Relaxed);
}

/// Whether the viewer is open (the menu under it takes no presses).
pub(super) fn is_open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

fn close() {
    OPEN.store(false, Ordering::Relaxed);
}

/// The hint `d` pages on from `at` (0-based), wrapping past either end.
fn turn(at: usize, d: isize) -> usize {
    (at as isize + d).rem_euclid(HINT_COUNT as isize) as usize
}

/// The page count under the pane for hint `at` (0-based): "1 / 38".
fn count(at: usize) -> String {
    format!("{} / {HINT_COUNT}", at + 1)
}

/// The count's rect on the loading screen's 640×448 screen: centred under the logo panel.
const COUNT: [f32; 4] = [260.0, 394.0, 120.0, 34.0];
/// The Back pill, bottom left (where the loading screen has nothing).
const BACK: [f32; 4] = [24.0, 394.0, 108.0, 34.0];
/// The page arrows' centres, either side of the pane, and their size.
const ARROWS: [[f32; 2]; 2] = [[22.0, 223.0], [618.0, 223.0]];
const ARROW: f32 = 22.0;
/// A swipe: a touch that travels this share of the window's width sideways.
const SWIPE: f32 = 0.06;

/// The viewer's nodes, rebuilt when the hint changes.
#[derive(Component)]
struct Root(usize);
/// Borders that keep their width on the 640×448 screen (px of it) as the window changes: each side's, 0 for none.
#[derive(Component)]
struct ScreenEdge([f32; 4]);
/// Text that keeps a size on the 640×448 screen (px of it) as the window changes.
#[derive(Component)]
struct ScreenText(f32);

/// The court picture behind the pane, kept covering the HUD's view at 4:3 (cropped, never squashed).
#[derive(Component)]
struct Behind;

/// The court whose loading picture is behind the pane (the disc's first).
const COURT: usize = 1;

/// The pane art, the court picture and each hint's picture once read (`None`: it didn't read).
#[derive(Resource, Default)]
struct Pictures {
    art: Option<Option<Handle<Image>>>,
    court: Option<Handle<Image>>,
    hints: std::collections::HashMap<usize, Option<Handle<Image>>>,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Pictures>().add_systems(Startup, from_env).add_systems(Update, (drive, show, fit).chain().after(super::step)).add_systems(Update, legend_keys.after(super::legend::fill));
}

/// `HST_MENU=hints[-N]` opens the viewer (on hint N, 1-based) for `--shot`.
fn from_env() {
    let Ok(s) = std::env::var("HST_MENU") else { return };
    let Some(rest) = s.strip_prefix("hints") else { return };
    open();
    if let Some(n) = rest.strip_prefix('-').and_then(|n| n.parse::<usize>().ok()) {
        AT.store(n.clamp(1, HINT_COUNT) - 1, Ordering::Relaxed);
    }
}

/// What the viewer heard this frame: a page to turn (−1 / +1) and Back.
#[allow(clippy::too_many_arguments)]
fn drive(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    gamepads: Query<&Gamepad>,
    bind: Res<Bindings>,
    window: Query<&Window, With<PrimaryWindow>>,
    (art, sound): (Option<Res<Art>>, Option<Res<Sound>>),
    (mut stick, mut was_open): (Local<f32>, Local<bool>),
) {
    if !is_open() {
        (*stick, *was_open) = (0.0, false);
        return;
    }
    // the frame it opens, the click or tap that opened it (a click's press, a tap's release) turns no page
    if !std::mem::replace(&mut *was_open, true) {
        return;
    }
    let play = |key: u8| {
        if let (Some(s), Some(Art(_, Some(b), _))) = (&sound, art.as_deref()) {
            s.play_menu(b, key);
        }
    };
    let mut d = 0isize;
    let mut back = false;
    if bind.key_just_pressed(&keys, Action::Left) || keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::KeyQ, KeyCode::PageUp]) {
        d -= 1;
    }
    if bind.key_just_pressed(&keys, Action::Right) || keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::KeyE, KeyCode::PageDown]) {
        d += 1;
    }
    back |= bind.key_just_pressed(&keys, Action::Cut) || keys.any_just_pressed([KeyCode::Escape, KeyCode::Backspace, KeyCode::BrowserBack]);
    let mut x = 0.0f32;
    for g in &gamepads {
        if g.any_just_pressed([GamepadButton::DPadLeft, GamepadButton::LeftTrigger]) {
            d -= 1;
        }
        if g.any_just_pressed([GamepadButton::DPadRight, GamepadButton::RightTrigger]) {
            d += 1;
        }
        back |= g.just_pressed(GamepadButton::East);
        let s = g.left_stick().x;
        if s.abs() > x.abs() {
            x = s;
        }
    }
    // the stick turns one page each time it's pushed past half way
    let pushed = if x < -0.5 { -1.0 } else if x > 0.5 { 1.0 } else { 0.0 };
    if pushed != 0.0 && pushed != *stick {
        d += pushed as isize;
    }
    *stick = pushed;
    if let Ok(win) = window.single() {
        // a swipe turns the page its way; a short touch is a tap
        let wide = win.width().max(1.0);
        // the window's left / right half as the pane sits in it: split at the HUD view's middle
        let mid = hst_base::widescreen::view(Vec2::new(win.width(), win.height())).center().x;
        let mut taps = Vec::new();
        for t in touches.iter_just_released() {
            let dx = t.position().x - t.start_position().x;
            if dx.abs() > SWIPE * wide {
                d += if dx < 0.0 { 1 } else { -1 };
            } else {
                taps.push(t.start_position());
            }
        }
        if mouse.just_pressed(MouseButton::Left) {
            taps.extend(win.cursor_position());
        }
        back |= mouse.just_pressed(MouseButton::Right);
        for p in taps {
            let at = hst_base::widescreen::screen_point(win, p);
            if inside(BACK, at) {
                back = true;
            } else {
                d += if p.x < mid { -1 } else { 1 };
            }
        }
    }
    if back {
        close();
        play(1);
    } else if d != 0 {
        AT.store(turn(AT.load(Ordering::Relaxed), d.signum()), Ordering::Relaxed);
        play(0);
    }
}

fn inside([x, y, w, h]: [f32; 4], p: Vec2) -> bool {
    (x..x + w).contains(&p.x) && (y..y + h).contains(&p.y)
}

/// The legend names the viewer's presses, not the page's under it: each device's ←→ Page and Back.
fn legend_keys(bind: Res<Bindings>, mut legend: ResMut<super::legend::Legend>) {
    use super::legend::{Act, Item, menu_keys};
    if !is_open() {
        return;
    }
    let item = |act: Act, label: &str| Item { act, label: label.into(), keys: menu_keys(act, &bind, false), dim: [false; 2] };
    for g in &mut legend.0 {
        g.items = vec![item(Act::LeftRight, "Page"), item(Act::Back, "Back")];
    }
}

/// Builds the viewer for the hint on show (again when it changes), and takes it down once closed.
fn show(mut commands: Commands, args: Res<crate::Args>, mut pics: ResMut<Pictures>, mut images: ResMut<Assets<Image>>, roots: Query<(Entity, &Root)>) {
    let at = AT.load(Ordering::Relaxed);
    let open = is_open();
    for (e, r) in &roots {
        if !open || r.0 != at {
            commands.entity(e).despawn();
        } else {
            return;
        }
    }
    if !open {
        return;
    }
    let need_art = pics.art.is_none();
    let need_hint = !pics.hints.contains_key(&at);
    if need_art || need_hint {
        let mut disc = hst_data::iso::Iso::open(&args.iso).map_err(|e| warn!("hints: {e}")).ok();
        if need_art {
            pics.art = Some(disc.as_mut().and_then(|d| loading::pane_art(d, &mut images)));
            pics.court = disc.as_mut().and_then(|d| loading::court_picture(d, &mut images, COURT));
        }
        if need_hint {
            let h = disc.as_mut().and_then(|d| loading::hint_picture(d, &mut images, at));
            pics.hints.insert(at, h);
        }
    }
    let art = pics.art.clone().flatten();
    let court = pics.court.clone();
    let wall = pics.hints.get(&at).cloned().flatten();
    let full = Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    // over the menu (`GlobalZIndex(10)`), under nothing it opens
    commands.spawn((Root(at), full, GlobalZIndex(12))).with_children(|p| {
        // as on the loading screen, a court's picture behind the see-through pane (the Settings page hidden under
        // it; black if it didn't read)
        let whole = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
        p.spawn((whole.clone(), BackgroundColor(Color::BLACK)));
        if let Some(court) = court {
            p.spawn((ImageNode { image_mode: NodeImageMode::Stretch, ..ImageNode::new(court) }, whole, Behind));
        }
        p.spawn(loading::screen_node()).with_children(|s| {
            if let Some(art) = &art {
                for n in loading::pane_nodes(art, wall) {
                    s.spawn(n);
                }
            }
            let white = Color::WHITE;
            // the arrows: chevrons drawn as two sides of a turned square
            for (i, [cx, cy]) in ARROWS.into_iter().enumerate() {
                let r = [cx - ARROW / 2.0, cy - ARROW / 2.0, ARROW, ARROW];
                let node = loading::screen_rect(r);
                // left, right, top, bottom
                let edge = if i == 0 { [3.0, 0.0, 0.0, 3.0] } else { [0.0, 3.0, 3.0, 0.0] };
                s.spawn((node, BorderColor::all(white), ScreenEdge(edge), UiTransform { rotation: Rot2::degrees(45.0), ..default() }));
            }
            // the count on a dark pill, readable over any court
            let mut tag = loading::screen_rect(COUNT);
            (tag.justify_content, tag.align_items, tag.border_radius) = (JustifyContent::Center, AlignItems::Center, BorderRadius::all(Val::Percent(50.0)));
            s.spawn((tag, BackgroundColor(Color::BLACK.with_alpha(0.45)))).with_child((Text::new(count(at)), TextFont::default(), TextColor(white), TextLayout::no_wrap(), ScreenText(22.0)));
            let mut pill = loading::screen_rect(BACK);
            (pill.justify_content, pill.align_items, pill.border, pill.border_radius) = (JustifyContent::Center, AlignItems::Center, UiRect::all(Val::Px(2.0)), BorderRadius::all(Val::Percent(50.0)));
            s.spawn((pill, BorderColor::all(white), ScreenEdge([1.5; 4]), BackgroundColor(Color::BLACK.with_alpha(0.35)))).with_child((Text::new("Back"), TextFont::default(), TextColor(white), TextLayout::no_wrap(), ScreenText(18.0)));
        });
    });
}

/// Keeps the viewer's text its size on the 640×448 screen (the largest 4:3 box in the HUD's view), and the court
/// picture covering the view at 4:3.
fn fit(window: Query<&Window, With<PrimaryWindow>>, mut q: Query<(&ScreenText, &mut TextFont)>, mut behind: Query<&mut Node, (With<Behind>, Without<ScreenEdge>)>, mut edges: Query<(&ScreenEdge, &mut Node), Without<Behind>>) {
    let Ok(win) = window.single() else { return };
    let v = hst_base::widescreen::view_size(win);
    let [l, t, w, h] = cover(v);
    for mut n in &mut behind {
        (n.left, n.top, n.width, n.height) = (Val::Percent(l), Val::Percent(t), Val::Percent(w), Val::Percent(h));
    }
    let unit = v.y.min(v.x * 0.75) / 448.0;
    for (e, mut n) in &mut edges {
        let [l, r, t, b] = e.0.map(|w| Val::Px(w * unit));
        let want = UiRect { left: l, right: r, top: t, bottom: b };
        if n.border != want {
            n.border = want;
        }
    }
    for (t, mut f) in &mut q {
        let px = (t.0 * unit).max(1.0);
        if f.font_size != bevy::text::FontSize::Px(px) {
            f.font_size = bevy::text::FontSize::Px(px);
        }
    }
}

/// A 4:3 picture covering a `v`-sized view, centred: left, top, width, height in percent of the view.
fn cover(v: Vec2) -> [f32; 4] {
    let (w, h) = (v.x.max(1.0), v.y.max(1.0));
    let (pw, ph) = if w * 3.0 > h * 4.0 { (100.0, 100.0 * w * 0.75 / h) } else { (100.0 * h * 4.0 / 3.0 / w, 100.0) };
    [(100.0 - pw) / 2.0, (100.0 - ph) / 2.0, pw, ph]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Paging wraps 1..38 both ways, and every hint is reached once in a lap.
    #[test]
    fn hints_page_wraps() {
        assert_eq!(HINT_COUNT, 38);
        assert_eq!(count(0), "1 / 38");
        assert_eq!(count(turn(0, -1)), "38 / 38");
        assert_eq!(count(turn(37, 1)), "1 / 38");
        let mut at = 0;
        let mut seen = [false; HINT_COUNT];
        for _ in 0..HINT_COUNT {
            seen[at] = true;
            at = turn(at, 1);
        }
        assert_eq!(at, 0);
        assert!(seen.iter().all(|&s| s));
        for _ in 0..HINT_COUNT {
            at = turn(at, -1);
        }
        assert_eq!(at, 0);
    }

    /// The Back pill and the count sit inside the 640×448 screen, clear of the pane's hint and of each other.
    #[test]
    fn hints_page_layout() {
        // the hint on the pane, as the loading screen places it
        let [hx, hy, hw, hh] = [64.0, 96.0, 512.0, 256.0];
        for [x, y, w, h] in [COUNT, BACK] {
            assert!(x >= 0.0 && y >= 0.0 && x + w <= 640.0 && y + h <= 448.0);
            assert!(y >= hy + hh || x + w <= hx || x >= hx + hw);
        }
        const { assert!(BACK[0] + BACK[2] <= COUNT[0]) };
        assert!(inside(BACK, Vec2::new(BACK[0] + 1.0, BACK[1] + 1.0)) && !inside(BACK, Vec2::new(320.0, 223.0)));
    }

    /// The court picture covers any view at 4:3: whole width on a wide one, whole height on a tall one, centred.
    #[test]
    fn hints_page_cover() {
        assert_eq!(cover(Vec2::new(1600.0, 900.0)), [0.0, (100.0 - 1600.0 * 0.75 / 9.0) / 2.0, 100.0, 1600.0 * 0.75 / 9.0]);
        assert_eq!(cover(Vec2::new(800.0, 600.0)), [0.0, 0.0, 100.0, 100.0]);
        let [l, t, w, h] = cover(Vec2::new(600.0, 1200.0));
        assert!((w - 1600.0 / 6.0).abs() < 1e-3 && h == 100.0 && t == 0.0 && (l + w / 2.0 - 50.0).abs() < 1e-3);
    }
}
