//! B221: mouse and touch on every menu screen. `layout` records a hit rect beside what it draws (`Draw::hit`); the
//! draw keeps the last frame's (`Hits`), and `pointer` turns the mouse and fingers into acts on them (`Pending`),
//! which `super::step` plays through `Menu::point` as the pointer's device (player 1's, else the keyboard's).
//!
//! Mouse: hovering a row or face moves the cursor there, a click chooses it (as ✕), the right button is Back, the
//! wheel steps up and down. Touch: a tap selects and chooses at once; a drag scrolls the list under it with the finger
//! and a flick keeps it going (B1078, `fling`), choosing nothing. A tap or click outside a popup is its Back
//! (`Draw::popup`). Hit rects are placed as their quads are
//! (`widescreen::place`), so they follow the art at any aspect; a press within `SLOP` of one still lands on it.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::window::{CursorOptions, PrimaryWindow};

use super::super::widescreen::{self, Anchor};
use super::{Dev, Effect, Menu, Press, Screen};

/// What a hit rect does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Act {
    /// Row `i` of the screen's list: hovering selects it, a tap selects it and presses `k` (usually ✕).
    Row(usize, Press),
    /// A character select tile: player `p`'s column's, the grid's `i`th (B306, B368: `Cell(p, i)`; B382: its place
    /// across every section, `tabs::flat`).
    Cell(usize, usize),
    /// B368: player `p`'s column's grid (under its tiles): the wheel and a finger's drag scroll it.
    Grid(usize),
    /// B368: player `p`'s column's grid scrolled `d` rows (sent by the wheel and drags, never hit-tested).
    Scroll(usize, i32),
    /// B423: player `p`'s column's more-below (`1`) / above (`-1`) pill: a tap scrolls its grid a page that way.
    Page(usize, i32),
    /// A court tile or umpire card in the confirm screen's picker: a tap hovers it, a tap on the hovered one keeps it.
    Pick(usize),
    /// A button: a tap is this press.
    Press(Press),
    /// M121: the lobby's item `i` around the online select while this machine's players pick: a tap presses `k` on it
    /// (`Menu::lobby_tap`).
    Lobby(usize, Press),
    /// B238: a seat's ✕: a tap takes its device off it.
    Drop(usize),
    /// B294: Settings tab `i` (`options::TABS`): a tap opens it.
    Tab(usize),
    /// B425: player `p`'s column's Get more chip (1P's, with no mods installed): a tap opens the Mods page's store.
    Store(usize),
    /// B382: player `p`'s column's section heading `i` (`tabs.rs`): a tap jumps to its first tile.
    Section(usize, usize),
    /// B371: seat `p`'s name picker's row or key `i`: hovering selects it, a tap presses it.
    Name(usize, usize),
    /// B373: the Mods pages' kind tab `i` (`mods_kind::KINDS`): a tap opens it.
    Kind(usize),
    /// B372: a Browse tile (cursor slot `i`): the mouse over it selects it; a tap selects it, a tap on the one a tap
    /// chose presses ✕ (a finger going down only, not hovering, so a drag scrolls without choosing).
    Tile(usize),
    /// B471: the Mods pages' Show tab `i` (`grid::SHOWS`) in the top bar: a tap opens it.
    Show(usize),
    /// M5d: a strip across a texture pack's before / after picture: the pointer over it (or a tap) puts the divider
    /// there (`i` of `grid::WIPES`).
    Wipe(u8),
    /// A court / umpire picker's row `r` (its band): the pointer over it focuses that row.
    Band(usize),
    /// A wheel notch (`true` down) away from the select columns: ↑↓, or ←→ along an open picker's row.
    Wheel(bool),
    /// B597: the mouse drags seat `p`'s card on the controller assignment, grabbed at the first point, now at the
    /// second (centred 640×448 units; sent while the button is held, never hit-tested).
    Carry(usize, [f32; 2], [f32; 2]),
    /// B597: the dragged card let go at this point: dropped on another seat it swaps with it.
    Land(usize, [f32; 2]),
    /// B1078: a finger's drag or flick moving the list a row (↑↓, or ←→ for rows side by side): as the arrow, but held
    /// at the list's ends (never round to its other end) and never more than a move (sent, never hit-tested).
    Drag(Press),
    /// B1091: a finger's drag or flick up and down a list (sent, never hit-tested): a list with a scroll position of
    /// its own follows it pixel for pixel (`pull`); on another, as `Drag` for each whole row.
    Pull(pull::Pull),
    /// M141: the Reload Mods button in the transfers pill's place: a tap restarts the game with the new mods.
    Reload,
}

/// ✕.
pub(super) const OK: Press = Press { up: false, down: false, left: false, right: false, ok: true, back: false, card: false, prev: false, next: false, page: false, name: false, hand: false, kind_prev: false, kind_next: false, settings: false, mode: false, brain: false, brain_back: false };

pub(super) fn press(f: impl FnOnce(&mut Press)) -> Act {
    let mut k = Press::default();
    f(&mut k);
    Act::Press(k)
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Hit {
    pub rect: [f32; 4],
    pub anchor: Anchor,
    pub act: Act,
}

/// The last drawn screen's hit rects (later drawn on top) and what a tap outside them does.
#[derive(Resource, Default)]
pub(super) struct Hits(pub Vec<Hit>, pub Option<Act>);

/// T150: the view and Menu Size `pointer` measures in, pinned: the whole window at this Menu Size, not the ones in force
/// (`widescreen::view`, `widescreen::menu_scale`, which are one per process). The live game never sets it; a test that
/// drives `pointer` does, since other tests running beside it change those.
#[derive(Resource, Clone, Copy)]
#[cfg_attr(not(test), allow(dead_code))]
pub(in crate::play) struct PinnedView(pub f32);

/// Acts waiting for `super::step` (tapped or only hovered).
#[derive(Resource, Default)]
pub(in crate::play) struct Pending(pub Vec<(Act, bool)>);

/// How far (640×448 px) a press may miss a rect and still hit it: farther for a finger.
const SLOP: f32 = 4.0;
const SLOP_TOUCH: f32 = 12.0;
/// A drag's step (448-high px) on a screen with no rows to measure (`fling::pitch`).
const DRAG: f32 = 40.0;

/// The act under `p` (fractions of the window, 0..1) on a window of aspect `aspect` at Menu Size `k`: the rect it's in (the last drawn
/// on top), else the nearest within `slop`.
pub(super) fn hit_at(hits: &[Hit], p: Vec2, aspect: f32, k: f32, slop: f32) -> Option<Act> {
    let (share, vshare) = widescreen::menu_shares(aspect, k);
    let mut best: Option<(f32, Act)> = None;
    for h in hits.iter().rev() {
        let [x, y, w, hh] = h.rect;
        let (left, width) = widescreen::place(x, w, share, h.anchor);
        let (top, height) = widescreen::vplace_in(y, hh, vshare, h.anchor);
        // to 640×448 units at the 4:3 screen's scale
        let (to_x, to_y) = (6.4 / share, 4.48 / vshare);
        let (x0, x1) = (left * to_x, (left + width) * to_x);
        let (y0, y1) = (top * to_y, (top + height) * to_y);
        let (px, py) = (p.x * 100.0 * to_x, p.y * 100.0 * to_y);
        let dx = (x0 - px).max(px - x1).max(0.0);
        let dy = (y0 - py).max(py - y1).max(0.0);
        let d = dx.hypot(dy);
        if d == 0.0 {
            return Some(h.act);
        }
        if d <= slop && best.is_none_or(|b| d < b.0) {
            best = Some((d, h.act));
        }
    }
    best.map(|b| b.1)
}


/// Where the mouse rests or a finger last went down (fractions of the view) and the view's aspect, for tooltips
/// (`over`); none while the mouse is hidden.
static AT: Mutex<Option<(Vec2, f32)>> = Mutex::new(None);

/// Whether the mouse rests or the last tap landed on `rect` (placed as `Draw::q` places it with `anchor`).
pub(super) fn over(rect: [f32; 4], anchor: Anchor) -> bool {
    // T34: in unit tests the mouse is never over anything drawn. `AT` is one per process and the tests that drive
    // `pointer` leave it wherever their mouse last went, while the other tests draw on their own threads at the same
    // time: a list that holds still under a resting mouse (`home::scrolled`) scrolled or not by which ran first.
    if cfg!(test) {
        return false;
    }
    let Some((p, aspect)) = *AT.lock().unwrap_or_else(|e| e.into_inner()) else { return false };
    hit_at(&[Hit { rect, anchor, act: Act::Wheel(false) }], p, aspect, widescreen::menu_scale(), 0.0).is_some()
}

/// The mouse pointer is hidden and ignored (hover and clicks) since a key or a pad button was pressed, until the mouse
/// moves or clicks again: a resting mouse never pulls the keyboard's or pad's cursor back to the row under it.
pub(in crate::play) static MOUSE_IDLE: AtomicBool = AtomicBool::new(false);

/// Keeps `MOUSE_IDLE` and the window's pointer visibility: any key or pad button hides it, mouse motion (more than
/// a resting mouse's jitter) or a click brings it back.
pub(in crate::play) fn mouse_idle(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion: MessageReader<bevy::window::CursorMoved>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    // the window's cursor moves, not raw MouseMotion: a browser sends that only while the canvas has focus
    let moved = motion.read().filter_map(|m| m.delta).sum::<Vec2>().length() > 2.0 || mouse.get_just_pressed().next().is_some();
    let pressed = keys.get_just_pressed().next().is_some() || pads.iter().any(|g| g.get_just_pressed().next().is_some() || g.left_stick().length() > 0.5);
    let idle = if moved { false } else if pressed { true } else { MOUSE_IDLE.load(Ordering::Relaxed) };
    MOUSE_IDLE.store(idle, Ordering::Relaxed);
    for mut c in &mut cursor {
        if c.visible == idle {
            c.visible = !idle;
        }
    }
}


/// The pointer's device: player 1's while it's a connected pad, else the keyboard (which a touch-only phone also is).
/// B437: on the controller assignment, the device driving it (`Menu::lead`) until it leaves.
pub(super) fn device(m: &Menu, pads: &[Entity]) -> Dev {
    match m.lead() {
        Some(Dev::Pad(e)) if pads.contains(&e) => Dev::Pad(e),
        _ => Dev::Keys,
    }
}

mod fling;
pub(super) mod pull;
mod point;
mod system;
#[cfg(test)]
pub(super) mod tests;
#[cfg(test)]
mod drag_tests;
#[cfg(test)]
mod pull_tests;
#[cfg(test)]
mod list_pull_tests;

pub(in crate::play) use system::pointer;
