//! M91a1: the on-screen pad of the native iPhone app, as the browser's (`web/touch.js`, B247): a virtual gamepad the
//! game reads like any controller, so menus and matches take it through the same bindings as a real pad (✕ = shot / OK,
//! ○ = slice / back, △ = lob, □, L1/R1, Select = swap hand, Start = pause; in a match L1/R1 also emote, `emote::touch`
//! knowing it by its name). Face buttons for the right thumb (B1004: in a curve, or the Classic diamond), the shoulders
//! and Select/Start along the top, clear of the notch and the home indicator (the window's safe area). It shows while no real controller is connected:
//! one connecting takes it away in the same frame, before any seat or slot sees both (B247). B656: unless it holds a
//! seat (it pressed Start on the splash, `seats::hold_touch`): then it stays and keeps playing as 1P, and the
//! controller joins as the next player.
//! B748: it isn't there at all, no gamepad, nothing drawn and no touch read, until the splash is tapped to start
//! ([`Tapped`]): before that every touch is the splash's, whose tap counts only in the screen's middle.
//!
//! In the menus, which take taps themselves (B221), the stick is a fixed circle at the bottom left, so taps anywhere else
//! reach the menu; in a match (the pause and result screens are menus) it appears wherever the left thumb lands in the
//! screen's left part. A touch keeps the control it landed on until it lifts, wherever it slides; the menus never see
//! it (its `Touches` press is taken back). Each finger counts on its own (B165, B274): a second finger on a button
//! neither presses it again nor lets it go when it lifts, and a button is down for at least one frame, so a tap shorter
//! than a frame still counts. A press gives the phone's light haptic tick (Settings → Gameplay → Vibration).
//!
//! M102: the Android app's too (`tools/apk.sh`), where native touches arrive as `TouchInput` like the iPhone's; its safe
//! area is the edge-to-edge window's system bars and camera cutout (`android.rs`), read by `widescreen` (M106), which
//! fits the view into it too. B421: at the Aspect Ratio's Stretch the view takes the whole screen, notch and all; the
//! pad's buttons still keep clear of the safe area (`Layout::new`), where a thumb would hit the island or the system's
//! home gesture.
//!
//! M102: it draws on its own camera, straight on the window: the UI (`hud_gamma`) is drawn only into the Aspect
//! Ratio's centred view, 16:9 by default on a phone, which would clip a pad laid out for the whole window (the
//! touches are the window's). It hides under the loading screen.
//!
//! The base app's (`mode.rs`): its pad entity and resource outlive every mode switch. On with `target_os = "ios"` or
//! `"android"`;
//! `HST_TOUCH=1` puts it on anywhere (a desktop touch screen, `--shot`s of its layout). Never touches the sim: it is
//! only a gamepad.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, GamepadInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::controls::{Action, Bindings};
use super::legend::{Act, Drawn, Item};

/// Sony's vendor id: the legend's hints show ✕ ○ □ △ for this pad on Auto (the browser's says the same in its id).
pub(super) const SONY: u16 = 0x054c;
/// The pad's name: `emote::touch` knows it by its start ("Touch controls", as the browser's).
const NAME: &str = if cfg!(target_os = "android") { "Touch controls (Android)" } else { "Touch controls (iPhone)" };

/// The Vibration setting (Settings → Gameplay), as the menus last had it.
pub static BUZZ: AtomicBool = AtomicBool::new(true);
/// B1004: Settings → Gameplay → Touch Layout's Classic: the face buttons in the diamond and the shoulder row along the
/// top, as before; off (Standard) they sit in a curve for the thumb, Pause and Camera at the top left, the emotes at
/// the top right.
pub static CLASSIC: AtomicBool = AtomicBool::new(false);
/// B1004: Fixed Stick: in a match too the stick stays on its circle at the bottom left instead of coming to the thumb.
pub static FIXED_STICK: AtomicBool = AtomicBool::new(false);
/// B1004: a match is running (with or without its pause up): Edit Touch Layout opens over the court then, over the
/// menu's backdrop otherwise (F110).
static IN_MATCH: AtomicBool = AtomicBool::new(false);
/// B1004: the drag-to-edit overlay is open (Settings → Touch Controls → Edit Touch Layout, from the pause or the menus).
pub static EDITING: AtomicBool = AtomicBool::new(false);
/// B1004: the overlay's Done was tapped: the menus save the edited layout (`custom_layout`) with the settings.
pub static SAVE_REQUESTED: AtomicBool = AtomicBool::new(false);
/// The pad is on show (no real controller took its place): the match's score panel goes along the top.
static SHOWN: AtomicBool = AtomicBool::new(false);
/// F135: no match is on at all (the Clubhouse and every page under it; a match's pause and result screen aside), as
/// `menu_form` last saw (it runs every frame from the first).
static FRONT: AtomicBool = AtomicBool::new(false);

/// B1004: the player's moves to the pad (Edit Touch Layout): the face buttons' and the stick's offsets, in `u`, and
/// sizes, in percent (`SCALES`). `Layout::of` keeps both on the screen whatever the offsets say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CustomLayout {
    pub buttons: [f32; 2],
    pub buttons_scale: u8,
    pub stick: [f32; 2],
    pub stick_scale: u8,
}

/// The sizes Edit Touch Layout's − and + step through, 5 % at a time.
const SCALES: std::ops::RangeInclusive<u8> = 75..=130;

impl CustomLayout {
    /// Where the layout puts everything itself.
    pub const DEFAULT: CustomLayout = CustomLayout { buttons: [0.0; 2], buttons_scale: 100, stick: [0.0; 2], stick_scale: 100 };

    /// A settings.txt line's value (`text`'s `touch_buttons` / `touch_stick`) read into it; false for another key.
    pub fn parse(&mut self, key: &str, v: &str) -> bool {
        let (off, scale) = match key {
            "touch_buttons" => (&mut self.buttons, &mut self.buttons_scale),
            "touch_stick" => (&mut self.stick, &mut self.stick_scale),
            _ => return false,
        };
        let n: Vec<f32> = v.split(',').filter_map(|n| n.trim().parse().ok()).filter(|n: &f32| n.is_finite()).collect();
        if let [x, y, s] = n[..] {
            *off = [x, y];
            *scale = (s as u8).clamp(*SCALES.start(), *SCALES.end());
        }
        true
    }

    /// Its settings.txt lines: each part's offset across, down, and size.
    pub fn text(&self) -> String {
        format!(
            "touch_buttons = {:.2}, {:.2}, {}\ntouch_stick = {:.2}, {:.2}, {}\n",
            self.buttons[0], self.buttons[1], self.buttons_scale, self.stick[0], self.stick[1], self.stick_scale
        )
    }
}

impl Default for CustomLayout {
    fn default() -> Self {
        Self::DEFAULT
    }
}

static CUSTOM: Mutex<CustomLayout> = Mutex::new(CustomLayout::DEFAULT);

/// The pad's layout as the player moved it (the settings', or the overlay's while it's open).
pub fn custom_layout() -> CustomLayout {
    *CUSTOM.lock().unwrap()
}

pub fn set_custom_layout(c: CustomLayout) {
    *CUSTOM.lock().unwrap() = c;
}

/// Whether a match is running (Edit Touch Layout opens over the court, not the menu's backdrop).
pub fn in_match() -> bool {
    IN_MATCH.load(Ordering::Relaxed)
}

/// B1004: Edit Touch Layout is over the court (the pause under it hides).
pub fn editing() -> bool {
    EDITING.load(Ordering::Relaxed)
}

/// B1004: whether the pad is on show, so the match's score panel puts both teams along the top, clear of it.
pub fn scores_on_top() -> bool {
    on() && SHOWN.load(Ordering::Relaxed)
}

/// B1004: the on-screen pad is on the screen this frame (Edit Touch Layout has something to move).
pub fn shown() -> bool {
    scores_on_top()
}

/// F135: the pad is on but put away: the menus with no match on work by taps alone (a Back button top-left, a tap on
/// every option), so its face buttons and stick are neither drawn nor take a finger there, and nothing keeps room for
/// them. Edit Touch Layout shows them all the same; a match (its pause and result screen too) keeps them.
pub fn tucked() -> bool {
    FRONT.load(Ordering::Relaxed) && !editing()
}

/// Whether this app is played by touch: the iPhone or Android app, or anything with `HST_TOUCH` set.
pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| cfg!(any(target_os = "ios", target_os = "android")) || std::env::var_os("HST_TOUCH").is_some_and(|v| v != "0"))
}

/// The buttons: ✕ ○ □ △ (face, the symbol with what it does under it) then L1 R1 Select Start (small, only the word),
/// each labelled by `LABELS`.
const KEYS: [GamepadButton; 8] = [
    GamepadButton::South,
    GamepadButton::East,
    GamepadButton::West,
    GamepadButton::North,
    GamepadButton::LeftTrigger,
    GamepadButton::RightTrigger,
    GamepadButton::Select,
    GamepadButton::Start,
];
const FACE: usize = 4;

/// B662: the words on the buttons (`KEYS` order): what each does on the screen as it stands, blank where it does
/// nothing, and whether a match is being played (□ is hidden then unless it asks for the point's replay). `relabel` sets them;
/// the browser's pad (`web/touch.js`) gets the same ones.
static LABELS: Mutex<(bool, [String; 8])> = Mutex::new((false, [const { String::new() }; 8]));
/// □'s index in `KEYS`.
const SQUARE: usize = 2;

/// Whether button `k` (`KEYS` order) is off the pad this frame: □ in a match (B765) unless it asks for the point's
/// replay (B983: it says "Replay" then), and B952: on a menu, a shoulder
/// row button (L1, R1, Select, Start) that does nothing there (no word), so no blank button sits over the page.
/// B1004: Edit Touch Layout shows the four face buttons (□ too: it moves with them) and no row (its bar is there).
fn hidden(k: usize) -> bool {
    if EDITING.load(Ordering::Relaxed) {
        return k >= FACE;
    }
    let labels = LABELS.lock().unwrap();
    hidden_with(labels.0, &labels.1, k)
}

/// `hidden` in a match (`play`) or not, with the buttons' `words`.
fn hidden_with(play: bool, words: &[String; 8], k: usize) -> bool {
    (k == SQUARE && play && words[k].is_empty()) || (k >= FACE && !play && words[k].is_empty())
}

/// B662: the buttons' words: in a match (`play`: no menu over it) the pad's bindings, L1 / R1 the emotes (B271) and
/// Select the camera where it switches one (`camera`), B983: □ "Replay" while it would ask for the point's replay
/// (`replay`); else what the menu's legend lists for the touch player (`items`).
fn labels(items: &[Item], play: bool, camera: bool, replay: bool, bind: &Bindings) -> [String; 8] {
    use GamepadButton as B;
    std::array::from_fn(|k| {
        let b = KEYS[k];
        if !play {
            return items.iter().find(|it| on_button(it.act, b)).map(|it| it.label.clone()).unwrap_or_default();
        }
        let word = match bind.pad_action(b) {
            _ if matches!(b, B::LeftTrigger | B::RightTrigger) => "Emote",
            Some(Action::Normal) => "Topspin",
            Some(Action::Cut) => "Slice",
            Some(Action::Lob) => "Lob",
            Some(Action::Camera) if camera => "Camera",
            Some(Action::Pause) => "Pause",
            Some(Action::Replay) if replay => "Replay",
            _ => "",
        };
        word.into()
    })
}

/// B1093: every word [`labels`] (and F133c's [`replay_words`]) can set in a match.
const MATCH_WORDS: [&str; 9] = ["Emote", "Topspin", "Slice", "Lob", "Camera", "Pause", "Replay", "Skip", "Next"];

/// F133c: while an instant replay plays (`replaying`), the face buttons say what they do to it: the one bound to
/// Slice skips it ("Skip"), Topspin's goes on to the next ("Next"), Lob's starts it over from another camera
/// ("Camera") while it can (`restartable`), else nothing; □ keeps Replay while it asks for one.
fn replay_words(words: &mut [String; 8], replaying: bool, restartable: bool, bind: &Bindings) {
    if !replaying {
        return;
    }
    for (k, w) in words[..FACE].iter_mut().enumerate() {
        let now = match bind.pad_action(KEYS[k]) {
            Some(Action::Cut) => "Skip",
            Some(Action::Normal) => "Next",
            Some(Action::Lob) if restartable => "Camera",
            Some(Action::Replay) => continue,
            _ => "",
        };
        if w != now {
            *w = now.into();
        }
    }
}

/// B1031: the main menus (no match on, its pause aside) take a tap on every option, so the shoulder row (L1, R1,
/// Select, Start) is off the pad there: its `words` blank, as a button that does nothing (`hidden_with`). The pause
/// keeps it (Start resumes).
fn menu_row_off(words: &mut [String; 8], play: bool, in_match: bool) {
    if !play && !in_match {
        words[FACE..].iter_mut().for_each(String::clear);
    }
}

/// B1031: whether the shoulder row is on the screen this frame: the pad shown, not being edited (its bar is there
/// instead) and one of the row's buttons with something to do. Nothing makes room for a row that isn't drawn.
pub fn row_drawn() -> bool {
    scores_on_top() && !editing() && !tucked() && (FACE..KEYS.len()).any(|k| !hidden(k))
}

/// Whether the legend's `act` is pad button `b`'s (as `legend::glyphs` draws it).
fn on_button(act: Act, b: GamepadButton) -> bool {
    use GamepadButton as B;
    match act {
        Act::Ok | Act::Select => b == B::South,
        Act::Back => b == B::East,
        Act::Page => b == B::West,
        Act::Card => b == B::North,
        Act::Costume => matches!(b, B::LeftTrigger | B::RightTrigger),
        Act::Hand => b == B::Select,
        Act::Start | Act::Name | Act::Go => b == B::Start,
        _ => false,
    }
}

/// B662: this frame's words, from the legend as drawn (`legend::Drawn`): the group with the touch pad in it, else the
/// keyboard's (whose seat the touch pad drives), else the first.
#[allow(clippy::too_many_arguments)]
fn relabel(
    drawn: Option<Res<Drawn>>,
    named: Query<(Entity, &Name), With<Gamepad>>,
    bind: Option<Res<Bindings>>,
    g: Option<Res<super::Game>>,
    pads: Option<Res<super::Pads>>,
    np: Option<Res<super::netplay::Netplay>>,
    gr: Option<Res<crate::graphics::Graphics>>,
    rules: Option<Res<crate::replay_choice::Choice>>,
) {
    let touch = |d: &Option<Entity>| d.is_some_and(|e| named.get(e).is_ok_and(|(_, n)| super::emote::is_touch(n)));
    let (Some(drawn), Some(bind)) = (drawn, bind) else { return };
    let group = drawn.0.iter().find(|g| g.devs.iter().any(touch)).or_else(|| drawn.0.iter().find(|g| g.devs.contains(&None))).or(drawn.0.first());
    let play = g.is_some() && !MENU.load(Ordering::Relaxed);
    let original = gr.is_some_and(|gr| gr.original);
    let replay = g.as_ref().is_some_and(|g| super::instant_replay::askable(g, rules.as_deref(), np.is_some()));
    let replaying = play && g.as_ref().is_some_and(|g| g.instant.replaying && matches!(g.phase, super::Phase::Serve | super::Phase::Rally));
    let restartable = g.as_ref().is_some_and(|g| super::instant_replay::restartable(g, np.is_some()));
    let camera = g.zip(pads).is_some_and(|(g, p)| super::alt_camera::offered(&g, &p, np.as_deref(), original));
    let mut now = (play, labels(group.map_or(&[][..], |g| &g.items), play, camera, replay, &bind));
    replay_words(&mut now.1, replaying, restartable, &bind);
    menu_row_off(&mut now.1, play, in_match());
    if EDITING.load(Ordering::Relaxed) {
        icons::set_preview(&labels(&[], true, false, true, &bind));
    }
    let mut was = LABELS.lock().unwrap();
    if *was != now {
        #[cfg(target_arch = "wasm32")]
        crate::web::touch_labels(&now.1, play);
        *was = now;
    }
}

/// Where everything sits on a window (logical px), landscape only (B1004: the apps hold the phone on its side): `u` is
/// min(7 % of the width, 12.5 % of the height).
#[derive(Clone, Debug, PartialEq)]
struct Layout {
    u: f32,
    /// The stick's size, as the player set it (1 = the layout's own).
    stick_scale: f32,
    /// Each button's box.
    keys: [Rect; 8],
    /// The match's stick area: the left 45 %, below the top 18 %.
    zone: Rect,
    /// The menus' / fixed stick's centre.
    corner: Vec2,
    /// The player's moves as laid out: their offsets cut back to what keeps everything on the screen.
    custom: CustomLayout,
}

impl Layout {
    /// The live pad's: the chosen style (`CLASSIC`) and the player's moves.
    fn new(size: Vec2, safe: [f32; 4]) -> Layout {
        Layout::of(size, safe, CLASSIC.load(Ordering::Relaxed), custom_layout())
    }

    /// `safe`: the safe-area insets, left, top, right, bottom; `classic`: the diamond, else Standard's curve; `custom`:
    /// the player's moves. The face buttons stay in the right half under the shoulder row, the stick in the left half
    /// (B1004), each on the screen however far they were moved: the safe area sets where they start, and a move may
    /// take them into its margin up to the screen's edge (B1012).
    fn of(size: Vec2, safe: [f32; 4], classic: bool, custom: CustomLayout) -> Layout {
        let [l, t, r, b] = safe;
        // B924: smaller by the Safe Area setting's margin, as the menus it sits over
        let u = (size.x * 0.07).min(size.y * 0.125) * super::widescreen::pad_scale();
        // face buttons by their right and bottom edges' distance from the safe area's, `d` across
        let face = |x: f32, y: f32, d: f32| Rect::from_corners(Vec2::new(size.x - r - u * x - u * d, size.y - b - u * y - u * d), Vec2::new(size.x - r - u * x, size.y - b - u * y));
        let small = |left: f32, w: f32, h: f32| Rect::from_corners(Vec2::new(left, t + u * 0.3), Vec2::new(left + u * w, t + u * (0.3 + h)));
        let mut keys = if classic {
            let small = |left: f32| small(left, 1.5, 0.7);
            [
                face(1.4, 0.3, 1.25),
                face(0.2, 1.5, 1.25),
                face(2.6, 1.5, 1.25),
                face(1.4, 2.7, 1.25),
                small(l + u * 0.4),
                small(size.x - r - u * 1.9),
                small(size.x / 2.0 - u * 1.8),
                small(size.x / 2.0 + u * 0.3),
            ]
        } else {
            let small = |left: f32| small(left, 1.3, 0.6);
            [
                // ✕ the biggest, in the curve's middle; ○ below left, △ above right, where the thumb swings
                face(1.45, 1.8, 1.45),
                face(2.25, 0.45, 1.2),
                // □: the menus' Page and the match's Replay between points (B983), small, above the curve's inner end
                // (the group no wider than the diamond: the menus' lane between the stick and the buttons keeps its room)
                face(2.6, 3.0, 1.0),
                face(0.35, 2.85, 1.2),
                // L1 / R1 (the emotes) at the top right, Select (Camera) and Start (Pause) at the top left
                small(size.x - r - u * 3.1),
                small(size.x - r - u * 1.6),
                small(l + u * 1.9),
                small(l + u * 0.4),
            ]
        };
        let below_row = t + u * 1.1;
        // the face buttons moved and sized as a group round their middle, then pushed back on the screen
        let s = custom.buttons_scale as f32 / 100.0;
        let group = |keys: &[Rect]| keys[1..FACE].iter().fold(keys[0], |g, k| g.union(*k));
        let mid = group(&keys).center();
        let want = Vec2::from(custom.buttons) * u;
        for k in &mut keys[..FACE] {
            *k = Rect::from_center_size(mid + (k.center() - mid) * s + want, k.size() * s);
        }
        // B1012: moved, they may go into the safe area's margin up to the screen's edge; the insets only set the defaults
        let room = Rect::from_corners(Vec2::new(size.x / 2.0, below_row), size);
        let fix = push_inside(group(&keys), room);
        for k in &mut keys[..FACE] {
            *k = Rect::from_center_size(k.center() + fix, k.size());
        }
        // the stick by its centre, in the left half
        let stick_scale = custom.stick_scale as f32 / 100.0;
        let reach = u * 1.3 * stick_scale;
        let home = Vec2::new(l + u * 1.7, size.y - b - u * 1.7);
        let at = home + Vec2::from(custom.stick) * u;
        let corner = at + push_inside(Rect::from_center_size(at, Vec2::splat(reach * 2.0)), Rect::from_corners(Vec2::new(0.0, below_row), Vec2::new(size.x / 2.0, size.y)));
        Layout {
            u,
            stick_scale,
            keys,
            zone: Rect::from_corners(Vec2::new(0.0, size.y * 0.18), Vec2::new(size.x * 0.45, size.y)),
            corner,
            custom: CustomLayout { buttons: ((want + fix) / u).into(), stick: ((corner - home) / u).into(), ..custom },
        }
    }

    /// The face buttons' box (Edit Touch Layout drags it).
    fn buttons(&self) -> Rect {
        self.keys[1..FACE].iter().fold(self.keys[0], |g, k| g.union(*k))
    }

    /// The stick base's radius: full tilt there.
    fn reach(&self) -> f32 {
        self.u * 1.3 * self.stick_scale
    }

    /// The button under `p`: a touch just past an edge (0.2 u) still hits it; face buttons are circles.
    fn key_at(&self, p: Vec2) -> Option<usize> {
        let pad = self.u * 0.2;
        self.keys.iter().position(|k| if k.width() == k.height() { p.distance(k.center()) <= k.width() / 2.0 + pad } else { k.inflate(pad).contains(p) })
    }

    /// The control under `p`: a button, else the stick (`menu` or Fixed Stick: its circle; floating match: the zone).
    fn control_at(&self, p: Vec2, menu: bool) -> Option<Control> {
        // B765: a hidden □ isn't there: no press, no haptic tick
        if let Some(k) = self.key_at(p).filter(|&k| !hidden(k)) {
            return Some(Control::Key(k));
        }
        let stick = if menu {
            p.distance(self.corner) <= self.reach()
        } else if FIXED_STICK.load(Ordering::Relaxed) {
            // a thumb a little off the circle still takes it in a match
            p.distance(self.corner) <= self.reach() * 1.35
        } else {
            self.zone.contains(p)
        };
        stick.then_some(Control::Stick)
    }
}

/// How far `r` moves to lie inside `room` (to its top left where it can't fit).
fn push_inside(r: Rect, room: Rect) -> Vec2 {
    let axis = |lo: f32, hi: f32, min: f32, max: f32| if lo < min { min - lo } else if hi > max { (max - hi).max(min - lo) } else { 0.0 };
    Vec2::new(axis(r.min.x, r.max.x, room.min.x, room.max.x), axis(r.min.y, r.max.y, room.min.y, room.max.y))
}

/// Edit Touch Layout's bar at the top's middle: −, +, Reset, Done.
fn edit_bar(size: Vec2, safe: [f32; 4], u: f32) -> [Rect; 4] {
    let ws = [u * 0.9, u * 0.9, u * 1.5, u * 1.5];
    let gap = u * 0.25;
    let mut x = (size.x - ws.iter().sum::<f32>() - gap * 3.0) / 2.0;
    let (y, h) = (safe[1] + u * 0.3, u * 0.8);
    ws.map(|w| {
        let r = Rect::new(x, y, x + w, y + h);
        x += w + gap;
        r
    })
}

/// B610: how far down the HUD's view the shoulder row (L1, R1, Select, Start) reaches on a `size` window, in
/// percent of the view's height; 0 without the pad or while its row isn't drawn (B1031: `row_drawn`). The score
/// panel's top half drops below it.
pub fn top_row(size: Vec2) -> f32 {
    if !on() || !row_drawn() {
        return 0.0;
    }
    row_bottom(&Layout::new(size, super::widescreen::safe_insets(size)), super::widescreen::view(size))
}

/// B633: the top edge of the face buttons on a `size` window (logical px from the top); `None` without the pad. The
/// split view's lower half keeps its players above them.
pub fn face_top(size: Vec2) -> Option<f32> {
    zones(size).map(|z| z[1].min.y)
}

/// B924: the left edge of the face buttons on a `size` window (logical px); `None` without the pad. The menus' text
/// along the foot (the Clubhouse's pads, disc and version) ends left of it.
pub fn face_left(size: Vec2) -> Option<f32> {
    zones(size).map(|z| z[1].min.x)
}

/// B924: the box round the shoulder row (L1, R1, Select, Start) on a `size` window (logical px); `None` without
/// the pad or while its row isn't drawn (B1031: `row_drawn`; never in the main menus). It runs along the top: the
/// Clubhouse's toggle and pills go under it.
pub fn row_box(size: Vec2) -> Option<Rect> {
    zones(size).filter(|_| row_drawn()).map(|z| z[0])
}

/// B936b: the shoulder row's box (`row_box`) and the face buttons' left edge (`face_left`) on a `size` window with
/// safe-area insets `safe` (left, top, right, bottom), whether or not the pad is on: the menus' tests lay a phone out.
pub fn pad_edges(size: Vec2, safe: [f32; 4]) -> (Rect, f32) {
    let [row, face, _] = pad_zones(size, safe);
    (row, face.min.x)
}

/// B952: the touch pad's three parts on a `size` window with safe-area insets `safe` (left, top, right, bottom),
/// whether or not the pad is on, in the chosen layout as the player moved it: the box round the shoulder row, round
/// the face buttons, and round the menus' fixed stick (its base). The menus' tests lay a phone out with it; `zones`
/// is the live window's.
pub fn pad_zones(size: Vec2, safe: [f32; 4]) -> [Rect; 3] {
    Layout::new(size, safe).zones()
}

impl Layout {
    /// `pad_zones` of this layout.
    fn zones(&self) -> [Rect; 3] {
        let row = self.keys[FACE + 1..].iter().fold(self.keys[FACE], |b, k| b.union(*k));
        [row, self.buttons(), Rect::from_center_size(self.corner, Vec2::splat(self.reach() * 2.0))]
    }
}

/// B952: `pad_zones` on a `size` window with this device's safe area; `None` without the pad.
pub fn zones(size: Vec2) -> Option<[Rect; 3]> {
    (on() && !tucked()).then(|| pad_zones(size, super::widescreen::safe_insets(size)))
}

/// How far down `view` (percent) layout `l`'s shoulder row reaches.
fn row_bottom(l: &Layout, view: Rect) -> f32 {
    ((l.zones()[0].max.y - view.min.y) / view.height() * 100.0).max(0.0)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Control {
    Key(usize),
    Stick,
}

/// The fingers on the pad and what it reports.
#[derive(Default, Debug)]
struct Fingers {
    /// Each touch on a control: the control it landed on.
    control: HashMap<u64, Control>,
    /// The fingers on each button.
    held: [Vec<u64>; 8],
    /// Each button down since that frame.
    down: [Option<u64>; 8],
    /// The stick's finger and its centre.
    stick: Option<(u64, Vec2)>,
    /// The stick's tilt, screen axes (+y down), within the unit circle.
    tilt: Vec2,
    /// B746: each finger on a control: where it was last seen and the frame it last moved (or landed).
    seen: HashMap<u64, (Vec2, u64)>,
    /// B746: a button whose lost fingers a new one replaced on that frame: up then, down again the next.
    again: [u64; 8],
    /// B765: the stick's last direction notch (`notch`).
    notch: Option<u8>,
}

/// B765: the stick's direction notch, 0..8 (45° sectors from right, centred on the axes and diagonals) once tilted
/// past the game's dead zone (48/127, `hst_sim::player::pad`), else none. ponytail: a round gate, not the game's
/// per-axis dead square; close enough for a feel cue.
fn notch(tilt: Vec2) -> Option<u8> {
    (tilt.length() >= 48.0 / 127.0).then(|| (tilt.y.atan2(tilt.x) / std::f32::consts::FRAC_PI_4).round().rem_euclid(8.0) as u8)
}

/// B746: frames a finger on a control can give no sign (no move) before a new finger landing on that control counts
/// it as lost (its end never reached us: iOS, touches spammed at launch) and takes over: half a second at 120 Hz, a
/// second at 60. A real thumb can rest that still, but never shares a button or the stick with another finger.
const QUIET: u64 = 60;

impl Fingers {
    /// A touch landed at `p` on frame `frame`: whether a control took it, and whether it pressed a button.
    fn land(&mut self, id: u64, p: Vec2, l: &Layout, menu: bool, frame: u64) -> (bool, bool) {
        if self.control.contains_key(&id) {
            return (true, false);
        }
        let control = l.control_at(p, menu);
        // B746: the control held only by fingers gone quiet: theirs ended without word, the new finger has it
        let lost = |f: &Fingers, ids: &mut dyn Iterator<Item = u64>| {
            let ids: Vec<u64> = ids.collect();
            (!ids.is_empty() && ids.iter().all(|h| f.seen.get(h).is_none_or(|&(_, at)| frame.saturating_sub(at) >= QUIET))).then_some(ids)
        };
        match control {
            Some(Control::Key(k)) => {
                if let Some(gone) = lost(self, &mut self.held[k].iter().copied()) {
                    info!("touch pad: button {k}'s finger(s) {gone:?} gave no sign for {QUIET}+ frames, a new one takes it (their end never came)");
                    for h in gone {
                        self.lift(h);
                    }
                    // up this frame, so the new finger presses it again on the next
                    self.down[k] = None;
                    self.again[k] = frame;
                    self.control.insert(id, Control::Key(k));
                    self.held[k].push(id);
                    self.seen.insert(id, (p, frame));
                    return (true, true);
                }
                self.control.insert(id, Control::Key(k));
                self.held[k].push(id);
                self.seen.insert(id, (p, frame));
                let new = self.down[k].is_none();
                self.down[k] = self.down[k].or(Some(frame));
                (true, new)
            }
            Some(Control::Stick) if self.stick.is_some_and(|(s, _)| lost(self, &mut std::iter::once(s)).is_some()) => {
                let (s, _) = self.stick.expect("checked");
                info!("touch pad: the stick's finger {s} gave no sign for {QUIET}+ frames, a new one takes it (its end never came)");
                self.lift(s);
                self.land(id, p, l, menu, frame)
            }
            // one stick finger at a time; another lands on nothing
            Some(Control::Stick) if self.stick.is_none() => {
                self.control.insert(id, Control::Stick);
                self.seen.insert(id, (p, frame));
                let fixed = menu || FIXED_STICK.load(Ordering::Relaxed);
                let center = if fixed { l.corner } else { p };
                self.stick = Some((id, center));
                self.tilt = if fixed { ((p - center) / l.reach()).clamp_length_max(1.0) } else { Vec2::ZERO };
                (true, false)
            }
            _ => (false, false),
        }
    }

    /// The stick's finger is at `p`. B746: any finger on a control seen somewhere new on frame `frame` is alive.
    fn slide(&mut self, id: u64, p: Vec2, l: &Layout, frame: u64) {
        if let Some(seen) = self.seen.get_mut(&id)
            && seen.0 != p
        {
            *seen = (p, frame);
        }
        if let Some((s, c)) = self.stick
            && s == id
        {
            self.tilt = ((p - c) / l.reach()).clamp_length_max(1.0);
        }
    }

    /// A touch lifted or was cancelled.
    fn lift(&mut self, id: u64) {
        self.seen.remove(&id);
        match self.control.remove(&id) {
            Some(Control::Key(k)) => self.held[k].retain(|&f| f != id),
            Some(Control::Stick) => {
                self.stick = None;
                self.tilt = Vec2::ZERO;
            }
            None => {}
        }
    }

    /// Frame `frame`'s end of its touches: a button no finger holds goes up once a frame has seen it down.
    fn settle(&mut self, frame: u64) {
        for k in 0..8 {
            if self.held[k].is_empty() && self.down[k].is_some_and(|f| f < frame) {
                self.down[k] = None;
            }
            // B746: a button a new finger took from lost ones, up for a frame, down again
            if !self.held[k].is_empty() && self.down[k].is_none() && self.again[k] < frame {
                self.down[k] = Some(frame);
            }
        }
    }

    /// Every finger and button let go.
    fn reset(&mut self) {
        *self = Fingers::default();
    }
}

/// B1004: Edit Touch Layout: open or not, the layout as it was when it opened (put back if it closes without Done),
/// whether − and + size the stick (else the face buttons), and the finger dragging one and where it was.
#[derive(Default)]
struct EditState {
    open: bool,
    was: CustomLayout,
    stick: bool,
    drag: Option<(u64, Vec2)>,
}

/// The pad: its gamepad entity, its fingers, whether it's on show and in menu form.
#[derive(Resource, Default)]
struct Pad {
    entity: Option<Entity>,
    connected: bool,
    shown: bool,
    menu: bool,
    frame: u64,
    fingers: Fingers,
    safe: [f32; 4],
    launch: Launch,
    edit: EditState,
}

/// B748: the player has tapped the splash to go (or the app started past it: no splash, a menu screen named by
/// `HST_MENU`, back from a match). Until then the pad isn't there at all: no gamepad, nothing drawn, no touch read, so
/// fingers spammed or a grip touch while the app opens only reach the splash (user 2026-11-20: they left the pad dead,
/// B746). Set by the splash (`main_menu::splash::tick`), and by `main.rs` for a start with no menus; never unset.
#[derive(Resource, Default, Debug)]
pub struct Tapped(pub bool);

/// B746: the first touches' phases logged after the pad comes (the phone's hst-log.txt), to see what a dead pad saw.
const LOG_TOUCHES: usize = 60;

/// B746: the pad's first touches, logged.
#[derive(Default, Debug)]
struct Launch {
    /// Touch events logged so far.
    logged: usize,
}

impl Launch {
    /// The first [`LOG_TOUCHES`] touch events after the start, each with what the pad did with it.
    fn log(&mut self, id: u64, what: &str, p: Vec2, did: &str) {
        if self.logged < LOG_TOUCHES {
            self.logged += 1;
            info!("touch {:04x} {what} at {:.0},{:.0}: {did}", id & 0xffff, p.x, p.y);
        }
    }
}

/// A menu is up (the main menu, the pause or result screen): the stick keeps to its corner.
static MENU: AtomicBool = AtomicBool::new(true);

/// Marks the pad's entities (its gamepad, its drawing).
#[derive(Component)]
struct Ours;
#[derive(Component)]
struct Root;
/// The pad's camera: after `hud_gamma`'s composite (order 51), on the whole window.
#[derive(Component)]
struct PadCamera;
#[derive(Component)]
struct KeyNode(usize);
#[derive(Component)]
struct Glyph(usize);
#[derive(Component)]
enum StickNode {
    Base,
    Knob,
}
/// Overlay UI for the live drag-to-edit mode.
#[derive(Component)]
enum EditUi {
    /// Toolbar buttons: 0 = `-`, 1 = `+`, 2 = `Reset`, 3 = `Done`.
    Bar(usize),
    /// Selection ring around cluster: 0 = right buttons, 1 = left stick.
    Box(usize),
}

pub fn plugin(app: &mut App) {
    if on() || cfg!(target_arch = "wasm32") {
        app.add_systems(PostUpdate, relabel.after(super::legend::draw)).add_systems(Last, menu_form);
    }
    // B749: the browser's pad (`web/touch.js`) waits for the splash's tap too
    #[cfg(target_arch = "wasm32")]
    app.init_resource::<Tapped>().add_systems(Last, page_start);
    if on() {
        input(app);
        app.add_systems(PostUpdate, draw.after(relabel).before(bevy::ui::UiSystems::Prepare));
    }
}

/// The pad's input side (all but its drawing).
fn input(app: &mut App) {
    app.init_resource::<Pad>()
        .init_resource::<Tapped>()
        .add_systems(PreUpdate, drive.after(bevy::input::InputSystems).before(crate::mode::hush));
}

/// The menus' form while no match is on, or its pause or result screen or an online match's bot-or-lobby question is
/// up (`web/touch.js` `hstTouchMenu`), so taps reach its pills.
fn menu_form(w: &World) {
    let in_match = w.get_resource::<super::Game>().is_some_and(|g| g.match_stats.result.is_none());
    // F110: Edit Touch Layout opens from the menus too; a match ending under it (the result screen, back to the menus)
    // shuts it, its moves undone (`drive`)
    if IN_MATCH.swap(in_match, Ordering::Relaxed) && !in_match {
        EDITING.store(false, Ordering::Relaxed);
    }
    // F135: no match at all: the pad put away (`tucked`), the browser's too
    // (Edit Touch Layout shows it: the browser's told whenever `tucked` turns, not just the match)
    FRONT.store(w.get_resource::<super::Game>().is_none(), Ordering::Relaxed);
    #[cfg(target_arch = "wasm32")]
    {
        static SENT: AtomicBool = AtomicBool::new(false);
        let t = tucked();
        if SENT.swap(t, Ordering::Relaxed) != t {
            crate::web::touch_tucked(t);
        }
    }
    let on = !in_match
        || super::front_end::paused(w)
        || w.get_resource::<super::netplay::OnlineNotice>().is_some_and(|n| n.ask);
    MENU.store(on, Ordering::Relaxed);
}

/// B749: tells the page's pad the splash was tapped (`web::touch_start`, once), so it shows and reads touches from then.
#[cfg(target_arch = "wasm32")]
fn page_start(tapped: Res<Tapped>) {
    if tapped.0 {
        crate::web::touch_start();
    }
}

/// The fingers → the pad's gamepad; shown or not; taps on it kept from the menus.
#[allow(clippy::too_many_arguments)]
fn drive(
    mut commands: Commands,
    mut pad: ResMut<Pad>,
    mut touches: ResMut<Touches>,
    window: Query<&Window, With<PrimaryWindow>>,
    ours: Query<(), With<Ours>>,
    mut gamepads: Query<(Entity, &mut Gamepad)>,
    mut connect: MessageWriter<GamepadConnectionEvent>,
    tapped: Res<Tapped>,
) {
    let pad = &mut *pad;
    pad.frame += 1;
    // B748: not before the splash's tap
    if !tapped.0 {
        return;
    }
    let Ok(win) = window.single() else { return };
    // a mode switch took it (`mode.rs` keeps only the pads connected): a new one
    let entity = match pad.entity.filter(|&e| ours.contains(e)) {
        Some(e) => e,
        None => {
            pad.connected = false;
            *pad.entity.insert(commands.spawn(Ours).id())
        }
    };
    let real = gamepads.iter().any(|(e, g)| e != entity && super::controls::readable(g));
    // B656: a seated touch pad stays beside the real one. iOS's no-disc page has none: it comes with the menu, so a
    // finger down as the disc is found never lands on it mid-switch (dead buttons after, user 2026-11-19)
    let shown = !disc_waiting() && (!real || pad.connected && hst_base::seats::touch_held());
    SHOWN.store(shown, Ordering::Relaxed);
    if shown != pad.shown {
        pad.shown = shown;
        pad.fingers.reset();
    }
    if !shown {
        // B1004: no pad, nothing to edit (a real controller took over): the overlay shuts, its moves undone below
        EDITING.store(false, Ordering::Relaxed);
        if pad.connected {
            // B247: gone before this frame's slots and seats see it beside the real pad
            commands.entity(entity).remove::<Gamepad>();
            pad.connected = false;
        }
        return;
    }
    if !pad.connected {
        connect.write(GamepadConnectionEvent::new(entity, GamepadConnection::Connected { name: NAME.into(), vendor_id: Some(SONY), product_id: None }));
        pad.connected = true;
    }
    // M106: the insets `widescreen` follows for the view
    let size = Vec2::new(win.width(), win.height());
    pad.safe = super::widescreen::safe_insets(size);
    let menu = MENU.load(Ordering::Relaxed);
    if menu != pad.menu {
        pad.menu = menu;
        if let Some((id, _)) = pad.fingers.stick {
            pad.fingers.lift(id);
        }
    }
    let editing = EDITING.load(Ordering::Relaxed);
    if editing != pad.edit.open {
        if editing {
            pad.edit = EditState { open: true, was: custom_layout(), ..default() };
            pad.fingers.reset();
        } else {
            // closed without Done (the pause went): undone
            set_custom_layout(pad.edit.was);
            pad.edit.open = false;
        }
    }
    let l = Layout::new(size, pad.safe);
    // F135: put away on the menus: every finger is the menu's, nothing held
    let tucked = tucked();
    if tucked && (!pad.fingers.control.is_empty() || pad.fingers.stick.is_some()) {
        pad.fingers.reset();
    }
    let frame = pad.frame;
    let launch = &mut pad.launch;
    if launch.logged < LOG_TOUCHES {
        let ends: Vec<_> = touches.iter_just_released().map(|t| (t.id(), "end", t.position())).chain(touches.iter_just_canceled().map(|t| (t.id(), "cancel", t.position()))).collect();
        for (id, what, p) in ends {
            launch.log(id, what, p, if pad.fingers.control.contains_key(&id) { "lets its control go" } else { "-" });
        }
    }
    // B1004: Edit Touch Layout takes every touch first: the fingers below find none, the gamepad lets all go
    let mut buzz = editing && edit(&mut pad.edit, &mut touches, size, pad.safe, &l);
    let f = &mut pad.fingers;
    let landed: Vec<_> = if tucked { Vec::new() } else { touches.iter_just_pressed().map(|t| (t.id(), t.position())).collect() };
    for (id, p) in landed {
        let (took, pressed) = f.land(id, p, &l, menu, frame);
        if took {
            touches.clear_just_pressed(id);
        }
        buzz |= pressed;
        if pad.launch.logged < LOG_TOUCHES {
            let did = match f.control.get(&id) {
                Some(Control::Key(k)) if pressed => format!("presses button {k}"),
                Some(Control::Key(k)) => format!("on button {k}, already down"),
                Some(Control::Stick) => "takes the stick".into(),
                None => "to the menus".into(),
            };
            pad.launch.log(id, "start", p, &did);
        }
    }
    for t in touches.iter() {
        f.slide(t.id(), t.position(), &l, frame);
    }
    let gone: Vec<u64> = touches.iter_just_released().chain(touches.iter_just_canceled()).map(|t| t.id()).collect();
    for id in gone {
        f.lift(id);
    }
    // a finger that's no longer down without its end reaching us lets its control go too
    let lost: Vec<u64> = f.control.keys().copied().filter(|&id| touches.get_pressed(id).is_none()).collect();
    for id in lost {
        f.lift(id);
    }
    f.settle(frame);
    // B765: in a match, the faintest tick each time the stick notches into another of its eight directions
    let notch = if menu { None } else { notch(f.tilt) };
    let notched = notch.is_some() && notch != f.notch;
    f.notch = notch;
    if notched && !buzz && BUZZ.load(Ordering::Relaxed) {
        #[cfg(target_os = "ios")]
        crate::ios::notch();
        #[cfg(target_os = "android")]
        crate::android::notch();
    }
    if buzz && BUZZ.load(Ordering::Relaxed) {
        #[cfg(target_os = "ios")]
        crate::ios::haptic();
        #[cfg(target_os = "android")]
        crate::android::haptic();
    }
    let Ok((_, mut g)) = gamepads.get_mut(entity) else { return };
    for (k, b) in KEYS.iter().enumerate() {
        let down = f.down[k].is_some();
        if down != g.pressed(*b) {
            if down {
                g.digital_mut().press(*b);
            } else {
                g.digital_mut().release(*b);
            }
            g.analog_mut().set(GamepadInput::Button(*b), if down { 1.0 } else { 0.0 });
        }
    }
    let tilt = f.tilt;
    let a = g.analog_mut();
    if a.get(GamepadInput::Axis(GamepadAxis::LeftStickX)) != Some(tilt.x) {
        a.set(GamepadInput::Axis(GamepadAxis::LeftStickX), tilt.x);
    }
    // a gamepad's +y is up
    if a.get(GamepadInput::Axis(GamepadAxis::LeftStickY)) != Some(-tilt.y) {
        a.set(GamepadInput::Axis(GamepadAxis::LeftStickY), -tilt.y);
    }
}

/// B1004: Edit Touch Layout's touches on layout `l`: the bar's buttons (− and + size the part last touched, Reset puts
/// the layout's own back, Done closes it to be saved), and a finger dragging the face buttons or the stick. Each move
/// is kept as laid out, so nothing goes off the screen and a drag past the edge comes straight back. Whether a bar
/// button was pressed.
fn edit(e: &mut EditState, touches: &mut Touches, size: Vec2, safe: [f32; 4], l: &Layout) -> bool {
    let mut c = l.custom;
    let mut pressed = false;
    let landed: Vec<_> = touches.iter_just_pressed().map(|t| (t.id(), t.position())).collect();
    for (id, p) in landed {
        touches.clear_just_pressed(id);
        let Some(i) = edit_bar(size, safe, l.u).iter().position(|r| r.inflate(l.u * 0.15).contains(p)) else {
            if l.buttons().inflate(l.u * 0.5).contains(p) {
                (e.stick, e.drag) = (false, Some((id, p)));
            } else if p.distance(l.corner) <= l.reach() * 1.5 {
                (e.stick, e.drag) = (true, Some((id, p)));
            }
            continue;
        };
        pressed = true;
        match i {
            0 | 1 => {
                let scale = if e.stick { &mut c.stick_scale } else { &mut c.buttons_scale };
                *scale = if i == 0 { scale.saturating_sub(5) } else { *scale + 5 }.clamp(*SCALES.start(), *SCALES.end());
            }
            2 => c = CustomLayout::DEFAULT,
            _ => {
                EDITING.store(false, Ordering::Relaxed);
                SAVE_REQUESTED.store(true, Ordering::Relaxed);
                e.open = false;
            }
        }
    }
    if let Some((id, last)) = e.drag {
        e.drag = touches.get_pressed(id).map(|t| {
            let off = if e.stick { &mut c.stick } else { &mut c.buttons };
            *off = (Vec2::from(*off) + (t.position() - last) / l.u).into();
            (id, t.position())
        });
    }
    set_custom_layout(Layout::of(size, safe, CLASSIC.load(Ordering::Relaxed), c).custom);
    pressed
}

/// The colours: `web/touch.js`'s white outlines over a dark wash.
const LINE: Color = Color::srgba(1.0, 1.0, 1.0, 0x55 as f32 / 255.0);
const WASH: Color = Color::srgba(0.0, 0.0, 0.0, 0x44 as f32 / 255.0);
const ON: Color = Color::srgba(1.0, 1.0, 1.0, 0x66 as f32 / 255.0);
const BASE: Color = Color::srgba(1.0, 1.0, 1.0, 0x22 as f32 / 255.0);
const EDIT_SEL: Color = Color::srgba(1.0, 0.88, 0.25, 0.9);
const EDIT_DIM: Color = Color::srgba(1.0, 1.0, 1.0, 0.35);

/// The pad drawn as it is this frame: spawned on first show, laid out for the window and its safe area.
#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    pad: Res<Pad>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    root: Query<Entity, With<Root>>,
    mut vis: Query<&mut Visibility, (With<Root>, Without<StickNode>, Without<EditUi>)>,
    mut camera: Query<&mut Camera, With<PadCamera>>,
    loading: Query<(), With<crate::mode::Loading>>,
    mut keys: Query<(&KeyNode, &mut Node, &mut BackgroundColor), (Without<Glyph>, Without<StickNode>, Without<EditUi>)>,
    mut glyphs: Query<(&Glyph, &mut Node, &mut ImageNode), (Without<KeyNode>, Without<StickNode>, Without<EditUi>)>,
    mut stick: Query<(&StickNode, &mut Node, &mut Visibility), (Without<KeyNode>, Without<Glyph>, Without<Root>, Without<EditUi>)>,
    mut edit_ui: Query<(&EditUi, &mut Node, &mut Visibility, &mut BorderColor), (Without<KeyNode>, Without<Glyph>, Without<StickNode>, Without<Root>)>,
    mut icons: icons::Icons,
    // ponytail: every word ever shown stays baked (a few dozen menu words)
    mut words: Local<HashMap<String, Option<(Handle<Image>, f32)>>>,
) {
    let Ok(win) = window.single() else { return };
    let Ok(root) = root.single() else {
        if pad.shown {
            let syms = std::array::from_fn(|k| images.add(symbol(k)));
            let bar_imgs = ["-", "+", "Reset", "Done"].map(|s| bake(&mut images, s));
            let stick = [false, true].map(|knob| icons::stick_image(knob).map(|im| images.add(im)));
            spawn(&mut commands, syms, bar_imgs, stick);
        }
        return;
    };
    let _ = root;
    let editing = EDITING.load(Ordering::Relaxed);
    let shown = pad.shown && loading.is_empty() && !tucked();
    for mut v in &mut vis {
        v.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    }
    for mut c in &mut camera {
        if c.is_active != shown {
            c.is_active = shown;
        }
    }
    if !shown {
        // B1093: under the loading screen, the pad's pictures and every word a match can put on it made now, not on
        // the pad's first show or a word's first use mid-match
        if pad.shown && !loading.is_empty() {
            icons.show(&mut images, &[None; 8]);
            for w in MATCH_WORDS {
                words.entry(w.to_string()).or_insert_with_key(|s| bake(&mut images, s));
            }
        }
        return;
    }
    let size = Vec2::new(win.width(), win.height());
    let l = Layout::new(size, pad.safe);
    let px = Val::Px;
    let place = |n: &mut Node, r: Rect| {
        let (x, y, w, h) = (px(r.min.x), px(r.min.y), px(r.width()), px(r.height()));
        if (n.left, n.top, n.width, n.height) != (x, y, w, h) {
            (n.left, n.top, n.width, n.height) = (x, y, w, h);
        }
    };
    // F130: the shot art and row icons in a match (and the edit's preview), and the words they go with
    let (art, labels) = {
        let now = LABELS.lock().unwrap();
        icons::pick(now.0, editing, &now.1)
    };
    icons.show(&mut images, &art);
    for (k, mut n, mut bg) in &mut keys {
        place(&mut n, l.keys[k.0]);
        let display = if hidden(k.0) { Display::None } else { Display::Flex };
        if n.display != display {
            n.display = display;
        }
        let r = if k.0 < FACE { BorderRadius::MAX } else { BorderRadius::all(px(l.u * 0.3)) };
        if n.border_radius != r {
            n.border_radius = r;
        }
        let pressed = !editing && (pad.fingers.down[k.0].is_some() || !pad.fingers.held[k.0].is_empty());
        let (border, justify, padding, c) = icons::key_look(k.0, art[k.0], l.keys[k.0].width(), pressed, WASH, ON);
        if (n.border, n.justify_content, n.padding) != (border, justify, padding) {
            (n.border, n.justify_content, n.padding) = (border, justify, padding);
        }
        bg.set_if_neq(BackgroundColor(c));
    }
    for (gl, mut n, mut img) in &mut glyphs {
        // F130: a row icon stands alone; the word under a shot's art sits a little smaller on its shelf
        let display = if gl.0 >= FACE && art[gl.0].is_some() { Display::None } else { Display::Flex };
        if n.display != display {
            n.display = display;
        }
        let word = words.entry(labels[gl.0].clone()).or_insert_with_key(|s| bake(&mut images, s));
        let (handle, aspect) = word.clone().unwrap_or_default();
        if img.image != handle {
            img.image = handle;
        }
        // the browser's font sizes (web/touch.js `fit`): .22 u under a face button's symbol, .3 u on the small ones,
        // shrunk to fit 85 % of the button's width
        let (size, room) = if art[gl.0].is_some() { (0.2, 0.7) } else if gl.0 < FACE { (0.22, 0.85) } else { (0.3, 0.85) };
        let h = (l.u * size).min(l.keys[gl.0].width() * room / aspect.max(0.01));
        let (w, h) = (px(h * aspect), px(h));
        if (n.width, n.height) != (w, h) {
            (n.width, n.height) = (w, h);
        }
    }
    let f = &pad.fingers;
    let centre = if pad.menu || editing || FIXED_STICK.load(Ordering::Relaxed) { Some(l.corner) } else { f.stick.map(|(_, c)| c) };
    for (s, mut n, mut v) in &mut stick {
        let (d, at) = match s {
            StickNode::Base => (l.u * 2.6 * l.stick_scale, centre),
            StickNode::Knob => (l.u * 1.2 * l.stick_scale, centre.map(|c| c + if editing { Vec2::ZERO } else { f.tilt * l.reach() })),
        };
        v.set_if_neq(if at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(at) = at {
            place(&mut n, Rect::from_center_size(at, Vec2::splat(d)));
        }
    }
    let bar = edit_bar(size, pad.safe, l.u);
    for (ui, mut n, mut v, mut bc) in &mut edit_ui {
        v.set_if_neq(if editing { Visibility::Inherited } else { Visibility::Hidden });
        if !editing {
            continue;
        }
        let (r, radius) = match *ui {
            EditUi::Bar(i) => (bar[i], l.u * 0.25),
            EditUi::Box(i) => {
                bc.set_if_neq(BorderColor::all(if pad.edit.stick == (i == 1) { EDIT_SEL } else { EDIT_DIM }));
                (if i == 0 { l.buttons().inflate(l.u * 0.2) } else { Rect::from_center_size(l.corner, Vec2::splat(l.reach() * 2.0 + l.u * 0.35)) }, l.u * 0.4)
            }
        };
        place(&mut n, r);
        let radius = BorderRadius::all(px(radius));
        if n.border_radius != radius {
            n.border_radius = radius;
        }
    }
}

/// The pad's nodes: the stick's base and knob, then the buttons: a face button's symbol (`syms`), and each one's word
/// (`draw` sets them), plus the edit overlay's selection boxes and top toolbar.
fn spawn(commands: &mut Commands, syms: [Handle<Image>; FACE], bar_imgs: [Option<(Handle<Image>, f32)>; 4], stick: [Option<Handle<Image>>; 2]) {
    let full = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    let abs = || Node { position_type: PositionType::Absolute, border_radius: BorderRadius::MAX, ..default() };
    // over the composited picture, black bars included: its own (HDR) main texture cleared clear, blended on top (a
    // camera sharing the composite's would write its own copy of the bars over them); no sprites, UI only by its target
    let out = bevy::camera::CameraOutputMode::Write { blend_state: Some(bevy::render::render_resource::BlendState::PREMULTIPLIED_ALPHA_BLENDING), clear_color: ClearColorConfig::None };
    let camera = commands
        .spawn((
            Ours,
            PadCamera,
            Camera2d,
            Camera { order: 60, clear_color: ClearColorConfig::Custom(Color::NONE), output_mode: out, is_active: false, ..default() },
            bevy::camera::Hdr,
            bevy::core_pipeline::tonemapping::Tonemapping::Linear, // P143: 0.19's None (0.20's None also drops dither and the clamp)
            Msaa::Off,
            bevy::camera::visibility::RenderLayers::none(),
        ))
        .id();
    commands.spawn((Ours, Root, full, Visibility::Hidden, UiTargetCamera(camera))).with_children(|p| {
        for i in 0..2 {
            p.spawn((
                EditUi::Box(i),
                Node { position_type: PositionType::Absolute, border: UiRect::all(Val::Px(2.5)), ..default() },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.18)),
                BorderColor::all(EDIT_DIM),
                Visibility::Hidden,
            ));
        }
        spawn_stick(p, stick);
        for k in 0..KEYS.len() {
            let node = Node { border: UiRect::all(Val::Px(2.0)), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..abs() };
            // the small buttons at the browser's 70 % opacity
            let a = if k < FACE { 1.0 } else { 0.7 };
            p.spawn((KeyNode(k), node, BackgroundColor(WASH), BorderColor::all(LINE.with_alpha(LINE.alpha() * a)))).with_children(|b| {
                icons::spawn_art(b, k);
                if let Some(sym) = syms.get(k) {
                    b.spawn((icons::Deco::Sym(k), Node { height: Val::Percent(34.0), aspect_ratio: Some(1.0), margin: UiRect::bottom(Val::Percent(4.0)), ..default() }, ImageNode::new(sym.clone())));
                }
                b.spawn((Glyph(k), Node::default(), ImageNode::default().with_color(Color::WHITE.with_alpha(a))));
            });
        }
        for (i, img) in bar_imgs.into_iter().enumerate() {
            let bg = if i == 3 { Color::srgba(0.16, 0.55, 0.28, 0.92) } else { Color::srgba(0.1, 0.1, 0.14, 0.88) };
            p.spawn((
                EditUi::Bar(i),
                Node {
                    position_type: PositionType::Absolute,
                    border: UiRect::all(Val::Px(2.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(bg),
                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.7)),
                Visibility::Hidden,
            ))
            .with_children(|b| {
                if let Some((handle, aspect)) = img {
                    b.spawn((Node { height: Val::Percent(52.0), aspect_ratio: Some(aspect), ..default() }, ImageNode::new(handle)));
                }
            });
        }
    });
}

/// F133a: the stick's base and knob under `p`: its frosted notched ring and glossy knob (`pictures`, base then knob),
/// plain circles where a picture is missing.
fn spawn_stick(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, pictures: [Option<Handle<Image>>; 2]) {
    let abs = || Node { position_type: PositionType::Absolute, border_radius: BorderRadius::MAX, ..default() };
    let [base, knob] = pictures;
    match base {
        Some(h) => p.spawn((StickNode::Base, abs(), ImageNode::new(h), Visibility::Hidden)),
        None => p.spawn((StickNode::Base, Node { border: UiRect::all(Val::Px(2.0)), ..abs() }, BackgroundColor(BASE), BorderColor::all(LINE), Visibility::Hidden)),
    };
    match knob {
        Some(h) => p.spawn((StickNode::Knob, abs(), ImageNode::new(h), Visibility::Hidden)),
        None => p.spawn((StickNode::Knob, abs(), BackgroundColor(ON), Visibility::Hidden)),
    };
}

/// A face button's symbol, ✕ ○ □ △ by `KEYS` index, white on clear.
fn symbol(k: usize) -> Image {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    use tiny_skia::{PathBuilder, Pixmap, Transform};
    const S: f32 = 96.0;
    let mut p = Pixmap::new(S as u32, S as u32).expect("size");
    let (c, r, w) = (S / 2.0, S * 0.36, S * 0.09);
    let mut pb = PathBuilder::new();
    match k {
        0 => {
            pb.move_to(c - r, c - r);
            pb.line_to(c + r, c + r);
            pb.move_to(c + r, c - r);
            pb.line_to(c - r, c + r);
        }
        1 => pb.push_circle(c, c, r),
        2 => pb.push_rect(tiny_skia::Rect::from_xywh(c - r * 0.9, c - r * 0.9, r * 1.8, r * 1.8).expect("rect")),
        _ => {
            pb.move_to(c, c - r);
            pb.line_to(c + r * 1.05, c + r * 0.75);
            pb.line_to(c - r * 1.05, c + r * 0.75);
            pb.close();
        }
    }
    super::menu_art::stroke_rgb(&mut p, &pb.finish().expect("path"), [255; 3], w, Transform::identity());
    Image::new(Extent3d { width: S as u32, height: S as u32, depth_or_array_layers: 1 }, TextureDimension::D2, super::menu_art::unpremultiply(p), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

/// B662: a button's word, white on clear in the menus' bold font, and its width / height (one line, ascent to
/// descent); None for a blank button.
fn bake(images: &mut Assets<Image>, s: &str) -> Option<(Handle<Image>, f32)> {
    use ab_glyph::Font;
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    use tiny_skia::{Pixmap, Transform};
    const S: f32 = 96.0;
    static FONT: OnceLock<ab_glyph::FontRef<'static>> = OnceLock::new();
    let font = FONT.get_or_init(|| ab_glyph::FontRef::try_from_slice(super::menu_art::BOLD).expect("font"));
    let path = super::menu_art::text_path(font, s)?;
    let k = S / font.height_unscaled();
    let w = (path.bounds().right() * k).ceil().max(1.0) as u32 + 4;
    let mut p = Pixmap::new(w, S as u32).expect("size");
    super::menu_art::fill_rgb(&mut p, &path, [255; 3], Transform::from_scale(k, k).post_translate(2.0, font.ascent_unscaled() * k));
    let img = Image::new(Extent3d { width: w, height: S as u32, depth_or_array_layers: 1 }, TextureDimension::D2, super::menu_art::unpremultiply(p), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    Some((images.add(img), w as f32 / S))
}

/// iOS's no-disc page is up (no disc found yet); other platforms never wait here (the web build has no disc module).
#[cfg(target_os = "ios")]
fn disc_waiting() -> bool {
    hst_base::disc::WAITING.load(Ordering::Relaxed)
}

#[cfg(not(target_os = "ios"))]
fn disc_waiting() -> bool {
    false
}

#[path = "touch_icons.rs"]
mod icons;

#[cfg(test)]
#[path = "touch_pad_blank_tests.rs"]
mod blank_tests;

#[cfg(test)]
#[path = "touch_pad_words_tests.rs"]
mod words_tests;

#[cfg(test)]
#[path = "touch_pad_tucked_tests.rs"]
mod tucked_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::touch::{TouchInput, TouchPhase};

    /// B765: no notch inside the dead zone; eight 45° sectors past it, one step per crossing.
    #[test]
    fn notches() {
        assert_eq!(notch(Vec2::new(0.3, 0.0)), None);
        assert_eq!(notch(Vec2::X), Some(0));
        assert_eq!(notch(Vec2::new(1.0, 0.41)), Some(0));
        assert_eq!(notch(Vec2::new(1.0, 0.42)), Some(1));
        assert_eq!(notch(-Vec2::Y), Some(6));
        assert_eq!(notch(Vec2::new(1.0, -0.1)), Some(0));
    }

    const SIZE: Vec2 = Vec2::new(852.0, 393.0);

    /// B662: the buttons say what they do: a menu's legend words on their buttons, the match's shots by the bindings
    /// (□ blank but while it asks for the point's replay), Select only where it switches a camera; nothing on the loading screen.
    #[test]
    fn buttons_say_what_they_do() {
        use super::super::legend::item;
        let bind = Bindings::default();
        let menu = [item(Act::Move, "Move", &[]), item(Act::Ok, "Choose", &[]), item(Act::Back, "Back", &[]), item(Act::Costume, "Page", &[])];
        assert_eq!(labels(&menu, false, false, false, &bind), ["Choose", "Back", "", "", "Page", "Page", "", ""]);
        let play = labels(&[], true, false, false, &bind);
        assert_eq!(play, ["Topspin", "Slice", "", "Lob", "Emote", "Emote", "", "Pause"]);
        assert_eq!(labels(&[], true, true, false, &bind)[6], "Camera");
        // B983: □ says Replay after a point while it would ask for the replay, and is on the pad only then
        let asking = labels(&[], true, false, true, &bind);
        assert_eq!(asking[SQUARE], "Replay");
        assert!(hidden_with(true, &play, SQUARE) && !hidden_with(true, &asking, SQUARE));
        // rebound: the words follow
        let (b, _) = Bindings::parse("topspin = PadEast\nslice = PadSouth\n");
        assert_eq!(labels(&[], true, false, false, &b)[..2], ["Slice", "Topspin"]);
        assert_eq!(labels(&[], false, false, false, &bind), [""; 8]);
    }

    /// F133c: through a playing instant replay ✕ says Next, ○ Skip, △ Camera only while the replay can start over,
    /// □ keeps Replay while it asks; rebound buttons follow their actions; out of a replay nothing changes.
    #[test]
    fn replay_buttons_say_skip_camera_next() {
        let bind = Bindings::default();
        let mut w = labels(&[], true, false, true, &bind);
        replay_words(&mut w, true, true, &bind);
        assert_eq!(w[..FACE], ["Next", "Skip", "Replay", "Camera"]);
        let mut w = labels(&[], true, false, false, &bind);
        replay_words(&mut w, true, false, &bind);
        assert_eq!(w[..FACE], ["Next", "Skip", "", ""]);
        assert!(hidden_with(true, &w, SQUARE));
        let mut w = labels(&[], true, false, false, &bind);
        replay_words(&mut w, false, true, &bind);
        assert_eq!(w, labels(&[], true, false, false, &bind));
        let (b, _) = Bindings::parse("topspin = PadEast
slice = PadSouth
");
        let mut w = labels(&[], true, false, false, &b);
        replay_words(&mut w, true, false, &b);
        assert_eq!(w[..2], ["Skip", "Next"]);
        // every word is baked under the loading screen (B1093)
        assert!(["Skip", "Camera", "Next"].iter().all(|w| MATCH_WORDS.contains(w)));
    }

    // an iPhone 15 Pro on its side: the Dynamic Island's side and the home indicator kept clear
    const PHONE: [f32; 4] = [59.0, 0.0, 59.0, 21.0];

    fn layout() -> Layout {
        Layout::of(SIZE, PHONE, false, CustomLayout::DEFAULT)
    }

    /// B610: with the pad on, the score panel's top Sets/Games strips (either corner, background and text) clear the
    /// shoulder row, in either layout, with and without safe-area insets.
    #[test]
    fn score_strip_clears_the_shoulders() {
        use super::super::{panel, widescreen};
        for ((size, safe), classic) in [
            (Vec2::new(1280.0, 720.0), [0.0; 4]),
            (SIZE, [59.0, 0.0, 59.0, 21.0]),
            (Vec2::new(1024.0, 768.0), [0.0; 4]),
        ]
        .into_iter()
        .flat_map(|s| [(s, false), (s, true)])
        {
            let [l, t, r, b] = safe;
            let view = Rect::from_corners(Vec2::new(l, t), size - Vec2::new(r, b));
            let aspect = view.width() / view.height();
            let lay = Layout::of(size, safe, classic, CustomLayout::DEFAULT);
            let drop = panel::drop_below(row_bottom(&lay, view), aspect);
            let px = |[x, y, w, h]: [f32; 4]| {
                let (left, width) = widescreen::pin(x, w, widescreen::share(aspect));
                let (top, height) = panel::vplace_clear(y, h, aspect, drop);
                Rect::from_corners(view.min + Vec2::new(left, top) / 100.0 * view.size(), view.min + Vec2::new(left + width, top + height) / 100.0 * view.size())
            };
            for strip in [[0.0, 16.0, 240.0, 20.0], [16.0, 14.0, 184.0, 24.0], [400.0, 16.0, 240.0, 20.0], [440.0, 14.0, 184.0, 24.0]] {
                let s = px(strip);
                for k in lay.keys[4..].iter() {
                    assert!(s.intersect(*k).is_empty(), "{size} {strip:?} {k:?} {s:?}");
                }
                // and not pushed far into the court
                assert!(s.min.y < lay.zone.min.y, "{size} {strip:?}");
            }
        }
    }

    #[test]
    fn layout_follows_the_browser() {
        let l = Layout::of(SIZE, PHONE, true, CustomLayout::DEFAULT);
        assert_eq!(l.u, (852.0f32 * 0.07).min(393.0 * 0.125));
        // ✕ at the bottom of the diamond, its right edge 1.4 u in from the safe area's
        assert!((l.keys[0].max.x - (SIZE.x - 59.0 - 1.4 * l.u)).abs() < 1e-3);
        assert!((l.keys[0].max.y - (SIZE.y - 21.0 - 0.3 * l.u)).abs() < 1e-3);
        // △ straight above it, ○ right, □ left
        assert!((l.keys[3].center().x - l.keys[0].center().x).abs() < 1e-3 && l.keys[3].center().y < l.keys[0].center().y);
        assert!(l.keys[1].center().x > l.keys[0].center().x && l.keys[2].center().x < l.keys[0].center().x);
        // no two buttons' touch areas overlap, all inside the window
        for i in 0..8 {
            assert!(l.keys[i].min.cmpge(Vec2::ZERO).all() && l.keys[i].max.cmple(SIZE).all(), "{i}");
            for j in 0..8 {
                if i != j {
                    assert_ne!(l.key_at(l.keys[i].center()), Some(j));
                }
            }
            assert_eq!(l.key_at(l.keys[i].center()), Some(i));
        }
        // the shoulders sit above the stick's zone; the menus' stick circle inside the window
        assert!(l.keys[4].max.y < l.zone.min.y);
        assert!(l.corner.x - l.reach() >= 59.0 && l.corner.y + l.reach() <= SIZE.y - 21.0);
    }

    /// B1004: in both layouts, on a phone and a tablet on their sides: the shoulder row along the top over the face
    /// buttons, the face buttons in the right half and the stick in the left, all inside the safe area, no two buttons
    /// on one spot; `pad_zones`' boxes are the layout's.
    #[test]
    fn both_layouts_keep_their_parts_apart() {
        for (size, safe) in [(SIZE, PHONE), (Vec2::new(1024.0, 768.0), [0.0; 4])] {
            let inside = Rect::from_corners(Vec2::new(safe[0], safe[1]), size - Vec2::new(safe[2], safe[3]));
            for classic in [false, true] {
                let l = Layout::of(size, safe, classic, CustomLayout::DEFAULT);
                let [row, face, stick] = l.zones();
                let what = format!("{size} classic {classic}");
                assert!(row.max.y < face.min.y && row.max.y < stick.min.y, "{what}");
                assert!(face.min.x >= size.x / 2.0 && stick.max.x <= size.x / 2.0, "{what}");
                for z in [row, face, stick] {
                    assert_eq!(z.union(inside), inside, "{what} {z:?}");
                }
                for i in 0..8 {
                    assert_eq!(l.key_at(l.keys[i].center()), Some(i), "{what} {i}");
                }
                assert_eq!(l.custom, CustomLayout::DEFAULT, "{what}: nothing to push back");
            }
        }
        // Standard: ✕ the biggest, Select and Start at the top left, L1 and R1 at the top right
        let l = layout();
        assert!(l.keys[1..FACE].iter().all(|k| k.width() < l.keys[0].width()));
        assert!(l.keys[6].max.x < SIZE.x / 2.0 && l.keys[7].max.x < SIZE.x / 2.0 && l.keys[4].min.x > SIZE.x / 2.0);
    }

    /// B1004: Edit Touch Layout's moves can't take the pad off the screen: dragged far off every way and at the biggest
    /// size, the face buttons stay in the right half under the row and the stick in the left, on the screen at any
    /// landscape shape; the moves kept are the ones that fit, so they lay out the same again.
    #[test]
    fn moved_too_far_the_pad_stays_on_the_screen() {
        for (size, safe) in [(SIZE, PHONE), (Vec2::new(1024.0, 768.0), [0.0; 4]), (Vec2::new(2400.0, 1080.0), [80.0, 0.0, 80.0, 30.0]), (Vec2::new(800.0, 640.0), [0.0; 4])] {
            for classic in [false, true] {
                for d in [Vec2::new(40.0, 40.0), Vec2::new(-40.0, -40.0), Vec2::new(40.0, -40.0), Vec2::new(-40.0, 40.0)] {
                    let c = CustomLayout { buttons: d.into(), buttons_scale: *SCALES.end(), stick: d.into(), stick_scale: *SCALES.end() };
                    let l = Layout::of(size, safe, classic, c);
                    let [row, face, stick] = l.zones();
                    let what = format!("{size} classic {classic} {d}");
                    // B1012: moved, they may use the inset's margin, but never leave the screen
                    let room = Rect::from_corners(Vec2::ZERO, size).inflate(1e-3);
                    assert!(room.contains(face.min) && room.contains(face.max), "{what} {face:?}");
                    assert!(room.contains(stick.min) && room.contains(stick.max), "{what} {stick:?}");
                    assert!(face.min.x >= size.x / 2.0 - 1e-3 && stick.max.x <= size.x / 2.0 + 1e-3, "{what} {face:?} {stick:?}");
                    assert!(face.min.y > row.max.y && stick.min.y > row.max.y, "{what}");
                    assert_ne!(l.custom, c, "{what}");
                    let again = Layout::of(size, safe, classic, l.custom).zones();
                    assert!(again.iter().zip(l.zones()).all(|(a, b)| a.min.distance(b.min) < 1e-2 && a.max.distance(b.max) < 1e-2), "{what}");
                }
            }
        }
    }

    /// B1012: on a phone with insets, Edit Touch Layout drags the face buttons and the stick into the safe area's
    /// margin up to the screen's own edge (the inset only sets where they start), never past it.
    #[test]
    fn a_cluster_moves_into_the_inset_up_to_the_edge() {
        for classic in [false, true] {
            for (d, right) in [(Vec2::new(40.0, 40.0), true), (Vec2::new(-40.0, 40.0), false)] {
                let c = CustomLayout { buttons: d.into(), stick: d.into(), ..CustomLayout::DEFAULT };
                let l = Layout::of(SIZE, PHONE, classic, c);
                let [_, face, stick] = l.zones();
                let what = format!("classic {classic} {d}");
                assert!((face.max.y - SIZE.y).abs() < 1e-3 && (stick.max.y - SIZE.y).abs() < 1e-3, "{what}: bottom {face:?} {stick:?}");
                if right {
                    assert!((face.max.x - SIZE.x).abs() < 1e-3, "{what}: right {face:?}");
                } else {
                    assert!(stick.min.x.abs() < 1e-3, "{what}: left {stick:?}");
                }
            }
        }
    }

    #[test]
    fn fingers_each_count_once_and_taps_last_a_frame() {
        let l = layout();
        let mut f = Fingers::default();
        let cross = l.keys[0].center();
        // a tap within one frame: down this frame, up only after the next has seen it
        assert_eq!(f.land(1, cross, &l, false, 10), (true, true));
        f.lift(1);
        f.settle(10);
        assert!(f.down[0].is_some());
        f.settle(11);
        assert!(f.down[0].is_none());
        // two fingers on ✕: the second neither presses again nor, lifting, lets go
        f.land(2, cross, &l, false, 20);
        assert_eq!(f.land(3, cross + Vec2::X, &l, false, 21), (true, false));
        f.lift(3);
        f.settle(22);
        assert!(f.down[0].is_some());
        f.lift(2);
        f.settle(23);
        assert!(f.down[0].is_none());
        // a tap on nothing isn't taken
        assert_eq!(f.land(4, Vec2::new(SIZE.x * 0.6, SIZE.y * 0.5), &l, false, 30), (false, false));
    }

    #[test]
    fn stick_follows_the_thumb_in_a_match_and_keeps_its_corner_in_menus() {
        let l = layout();
        let mut f = Fingers::default();
        let at = Vec2::new(200.0, 250.0);
        assert!(f.land(1, at, &l, false, 1).0);
        f.slide(1, at + Vec2::new(l.reach() * 0.5, 0.0), &l, 1);
        assert!((f.tilt - Vec2::new(0.5, 0.0)).length() < 1e-5);
        // past the base: full tilt
        f.slide(1, at + Vec2::new(0.0, -l.reach() * 3.0), &l, 2);
        assert!((f.tilt - Vec2::new(0.0, -1.0)).length() < 1e-5);
        // a second thumb on the zone takes nothing
        assert!(!f.land(2, at + Vec2::splat(30.0), &l, false, 2).0);
        f.lift(1);
        assert_eq!(f.tilt, Vec2::ZERO);
        // menus: only the corner circle, centred there wherever the thumb lands in it
        assert!(!f.land(3, at, &l, true, 3).0);
        assert!(f.land(4, l.corner + Vec2::new(10.0, 0.0), &l, true, 3).0);
        f.slide(4, l.corner + Vec2::new(l.reach() * 0.25, 0.0), &l, 3);
        assert!((f.tilt.x - 0.25).abs() < 1e-5);
    }

    /// B746: a finger whose end never came (a touch iOS lost) doesn't keep a button or the stick from the next one:
    /// gone quiet, a new finger landing there takes over, and the button goes up for a frame and down again.
    #[test]
    fn a_lost_finger_gives_way() {
        let l = layout();
        let mut f = Fingers::default();
        let cross = l.keys[0].center();
        f.land(1, cross, &l, false, 10);
        f.settle(10);
        // a second finger soon after: as before, no second press
        assert_eq!(f.land(2, cross, &l, false, 20), (true, false));
        f.lift(2);
        // finger 1 never lifts and never moves: a finger landing past QUIET takes ✕, up this frame, down the next
        let late = 10 + QUIET;
        assert_eq!(f.land(3, cross, &l, false, late), (true, true));
        assert!(!f.control.contains_key(&1) && f.held[0] == [3]);
        f.settle(late);
        assert!(f.down[0].is_none());
        f.settle(late + 1);
        assert_eq!(f.down[0], Some(late + 1));
        f.lift(3);
        f.settle(late + 2);
        assert!(f.down[0].is_none());
        // a finger that moves lately is alive: the stick keeps it
        let at = Vec2::new(200.0, 250.0);
        assert!(f.land(4, at, &l, false, 100).0);
        f.slide(4, at + Vec2::X, &l, 100 + QUIET);
        assert!(!f.land(5, at, &l, false, 101 + QUIET).0);
        // still from then on: the next thumb takes the stick, centred where it lands
        assert!(f.land(6, at + Vec2::Y * 20.0, &l, false, 100 + 2 * QUIET).0);
        assert_eq!(f.stick, Some((6, at + Vec2::Y * 20.0)));
        assert!(!f.control.contains_key(&4));
    }

    /// B748: before the splash's tap the pad isn't there: no gamepad, every touch left to the menus (the splash), even
    /// on ✕'s spot; after it the pad comes, a finger still down from before holds nothing, a new one plays.
    #[test]
    fn no_pad_till_the_splash_is_tapped() {
        let _held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        hst_base::seats::hold_touch(false);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, bevy::window::WindowPlugin::default()));
        app.insert_resource(super::super::controls::Bindings::default());
        input(&mut app);
        let win = app.world_mut().query_filtered::<Entity, With<PrimaryWindow>>().single(app.world()).unwrap();
        app.world_mut().query::<&mut Window>().single_mut(app.world_mut()).unwrap().resolution.set(SIZE.x, SIZE.y);
        app.update();
        app.update();
        let touch = |app: &mut App, phase, p: Vec2, id| {
            app.world_mut().write_message(TouchInput { phase, position: p, window: win, force: None, id });
            app.update();
        };
        let pads = |app: &mut App| app.world_mut().query::<&Gamepad>().iter(app.world()).count();
        let cross = |app: &mut App| app.world_mut().query::<&Gamepad>().iter(app.world()).any(|g| g.pressed(GamepadButton::South));
        let l = Layout::new(SIZE, [0.0; 4]);
        touch(&mut app, TouchPhase::Started, l.keys[0].center(), 1);
        assert!(app.world().resource::<Touches>().just_pressed(1), "the splash sees it");
        assert_eq!(pads(&mut app), 0);
        assert!(app.world().resource::<Pad>().entity.is_none() && app.world().resource::<Pad>().fingers.control.is_empty());
        // the splash's tap
        app.world_mut().resource_mut::<Tapped>().0 = true;
        app.update();
        app.update();
        assert_eq!(pads(&mut app), 1);
        // finger 1, down since before, slides and lifts on ✕: nothing
        touch(&mut app, TouchPhase::Moved, l.keys[0].center() + Vec2::X, 1);
        assert!(!cross(&mut app));
        touch(&mut app, TouchPhase::Ended, l.keys[0].center(), 1);
        // a new touch on ✕ presses it
        touch(&mut app, TouchPhase::Started, l.keys[0].center(), 3);
        assert!(cross(&mut app));
    }

    /// The pad as the app reads it: a gamepad named for `emote::touch`, its presses kept from the menus' `Touches`,
    /// gone in the frame a real pad connects.
    #[test]
    fn a_gamepad_the_menus_dont_see_and_a_real_pad_replaces() {
        let _held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        hst_base::seats::hold_touch(false);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, bevy::window::WindowPlugin::default()));
        app.insert_resource(super::super::controls::Bindings::default());
        input(&mut app);
        app.insert_resource(Tapped(true));
        let win = app.world_mut().query_filtered::<Entity, With<PrimaryWindow>>().single(app.world()).unwrap();
        app.world_mut().query::<&mut Window>().single_mut(app.world_mut()).unwrap().resolution.set(SIZE.x, SIZE.y);
        app.update();
        app.update();
        let touch = |app: &mut App, phase, p: Vec2, id| {
            app.world_mut().write_message(TouchInput { phase, position: p, window: win, force: None, id });
        };
        // (entity, name, ✕ just pressed, ✕ held, the left stick)
        let pad = |app: &mut App| {
            let mut q = app.world_mut().query::<(Entity, &Gamepad, &Name)>();
            q.iter(app.world()).map(|(e, g, n)| (e, n.to_string(), g.just_pressed(GamepadButton::South), g.pressed(GamepadButton::South), g.left_stick())).next()
        };
        let (e, name, ..) = pad(&mut app).expect("connected");
        assert!(name.starts_with("Touch controls"));
        let l = Layout::new(SIZE, [0.0; 4]);
        // ✕ tapped within one frame
        touch(&mut app, TouchPhase::Started, l.keys[0].center(), 1);
        touch(&mut app, TouchPhase::Ended, l.keys[0].center(), 1);
        app.update();
        let (_, _, just, held, _) = pad(&mut app).unwrap();
        assert!(just && held);
        assert!(!app.world().resource::<Touches>().any_just_pressed());
        app.update();
        assert!(!pad(&mut app).unwrap().3);
        // a tap away from the controls reaches the menus
        touch(&mut app, TouchPhase::Started, Vec2::new(SIZE.x * 0.6, 100.0), 2);
        app.update();
        assert!(app.world().resource::<Touches>().just_pressed(2));
        touch(&mut app, TouchPhase::Ended, Vec2::new(SIZE.x * 0.6, 100.0), 2);
        // the menus' stick, pushed right
        touch(&mut app, TouchPhase::Started, l.corner, 3);
        app.update();
        touch(&mut app, TouchPhase::Moved, l.corner + Vec2::new(l.reach(), 0.0), 3);
        app.update();
        assert!((pad(&mut app).unwrap().4 - Vec2::X).length() < 1e-5);
        // a controller connects: the touch pad's gone in the frame its Gamepad shows up
        let real = app.world_mut().spawn_empty().id();
        app.world_mut().write_message(GamepadConnectionEvent::new(real, GamepadConnection::Connected { name: "Xbox".into(), vendor_id: Some(0x045e), product_id: Some(1) }));
        app.update();
        let names: Vec<String> = app.world_mut().query::<(&Gamepad, &Name)>().iter(app.world()).map(|(_, n)| n.to_string()).collect();
        assert_eq!(names, ["Xbox"]);
        assert!(app.world().get::<Gamepad>(e).is_none());
    }

    /// `seats::hold_touch` is global: the tests that set it take turns.
    pub(super) static HELD: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// B656: the touch pad holding a seat (1P's, from the splash) stays when a controller connects, and both are read.
    #[test]
    fn a_seated_touch_pad_stays_beside_a_real_pad() {
        let _held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, bevy::window::WindowPlugin::default()));
        app.insert_resource(super::super::controls::Bindings::default());
        input(&mut app);
        app.insert_resource(Tapped(true));
        app.world_mut().query::<&mut Window>().single_mut(app.world_mut()).unwrap().resolution.set(SIZE.x, SIZE.y);
        app.update();
        app.update();
        hst_base::seats::hold_touch(true);
        let real = app.world_mut().spawn_empty().id();
        app.world_mut().write_message(GamepadConnectionEvent::new(real, GamepadConnection::Connected { name: "Xbox".into(), vendor_id: Some(0x045e), product_id: Some(1) }));
        app.update();
        app.update();
        let names = |app: &mut App| {
            let mut n: Vec<String> = app.world_mut().query::<(&Gamepad, &Name)>().iter(app.world()).map(|(_, n)| n.to_string()).collect();
            n.sort();
            n
        };
        assert_eq!(names(&mut app), [NAME, "Xbox"]);
        assert!(app.world().resource::<Pad>().shown);
        // its seat let go (back on the splash, say): the real pad has the screen to itself, as before
        hst_base::seats::hold_touch(false);
        app.update();
        assert_eq!(names(&mut app), ["Xbox"]);
        // and taking a seat again doesn't bring it back: only a pad the menus can see takes one
        hst_base::seats::hold_touch(true);
        app.update();
        assert_eq!(names(&mut app), ["Xbox"]);
        hst_base::seats::hold_touch(false);
    }

    /// B985: in a match the touch pad's □ is off the pad through the rally, on it saying Replay once the point's
    /// replay can be asked for (after the point, and as each replay ends while Replays per Point, 2 here, allows
    /// another), and off once they're used up, by the systems that set it.
    #[test]
    fn square_shows_while_a_replay_can_be_asked_for() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        use bevy::ecs::system::RunSystemOnce;
        use super::super::Phase;
        let _held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = super::super::instant_replay::tests::app(false);
        app.insert_resource(crate::replay_choice::Choice { per_point: 2, ..Default::default() });
        app.insert_resource(super::super::controls::Bindings::default());
        app.init_resource::<Drawn>();
        // whether □ was seen off in a rally, and on (then pressed) / off with 0, 1, 2 of the point's replays asked
        let (mut rally, mut asked, mut used) = (false, [false; 2], false);
        // F133c: a playing replay's ✕ / ○ / △ words seen
        let mut replay_seen = false;
        for _ in 0..60 * 60 * 6 {
            app.world_mut().run_schedule(FixedUpdate);
            app.world_mut().run_system_once(menu_form).unwrap();
            app.world_mut().run_system_once(relabel).unwrap();
            let g = app.world().resource::<super::super::Game>();
            let i = &g.instant;
            let (on, word) = (!hidden(SQUARE), LABELS.lock().unwrap().1[SQUARE].clone());
            let post = g.phase == Phase::Post && i.shown != 0 && !i.pending;
            if i.replaying && matches!(g.phase, Phase::Serve | Phase::Rally) {
                let w = LABELS.lock().unwrap().1.clone();
                assert_eq!((w[0].as_str(), w[1].as_str()), ("Next", "Skip"), "a playing replay's ✕ / ○");
                assert_eq!(w[3] == "Camera", super::super::instant_replay::restartable(g, false), "△ says Camera while it starts the replay over");
                replay_seen = true;
            }
            if g.phase == Phase::Rally && !i.replaying {
                assert!(!on, "□ on the pad in a rally");
                rally = true;
            } else if post && i.point_asked < 2 && (asked[0] || !i.replaying) && !asked[i.point_asked as usize] {
                let n = i.point_asked;
                assert!(on && word == "Replay", "□ not on the pad saying Replay with {n} replays asked ({on}, {word:?})");
                asked[n as usize] = true;
                app.world_mut().resource_mut::<super::super::Pads>().slots[0].serve = true;
            } else if post && i.point_asked == 2 {
                assert!(!on, "□ still on the pad with the point's replays used up");
                used = true;
                break;
            }
        }
        MENU.store(true, Ordering::Relaxed);
        *LABELS.lock().unwrap() = (false, [const { String::new() }; 8]);
        assert!(replay_seen, "no replay played");
        assert!(rally && asked == [true; 2] && used, "the match never got there (rally {rally}, asked {asked:?}, used up {used})");
    }

    /// F110: Edit Touch Layout stays open in the menus (no match on), and a match ending under it shuts it.
    #[test]
    fn editing_stays_open_outside_a_match_and_shuts_as_one_ends() {
        use bevy::ecs::system::RunSystemOnce;
        let _held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        let mut w = World::new();
        IN_MATCH.store(false, Ordering::Relaxed);
        EDITING.store(true, Ordering::Relaxed);
        w.run_system_once(menu_form).unwrap();
        assert!(editing() && !in_match(), "shut in the menus");
        IN_MATCH.store(true, Ordering::Relaxed);
        w.run_system_once(menu_form).unwrap();
        assert!(!editing(), "still open after the match ended");
        MENU.store(true, Ordering::Relaxed);
        FRONT.store(false, Ordering::Relaxed);
    }
}
