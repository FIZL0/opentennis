//! The mouse, fingers and wheel turned into `Pending` acts (the `pointer` system).

use super::*;

/// Where the mouse was, the finger down (its id, where it went down, where the last drag step was, whether it
/// dragged), the wheel's part-notches and when a finger last touched (the browser's mouse events copied from a touch
/// are dropped).
#[derive(Default)]
pub(in crate::play::main_menu) struct State {
    mouse: Option<Vec2>,
    /// B233: the row or face the mouse is over: hovering selects only on moving onto a new one, so a resting mouse
    /// that reports a jitter (sub-pixel moves, a compositor re-sending it, a pad's touchpad) can't pull the pad's or
    /// keyboard's cursor back every frame.
    hovered: Option<Act>,
    finger: Option<(u64, Vec2, Vec2, bool)>,
    wheel: f32,
    touched: f32,
    /// B597: the left button went down on a card the assignment can drag: its seat, where it went down (window px),
    /// where it was last carried to (none until it moves far enough to be a drag); its click waits for the release.
    press: Option<(usize, Vec2, Option<Vec2>)>,
    /// F31a: the finger went down on a player card the Ready to play? screen can drag: its slot, where the finger was
    /// last carried to (none until it moves far enough to be a drag; else a tap).
    finger_card: Option<(usize, Option<Vec2>)>,
    /// B1078: the finger's drag (none until it goes past `fling::SLOP_DRAG`), and a flicked list still going.
    drag: Option<fling::Drag>,
    fling: Option<fling::Fling>,
    /// B1181: when the finger went down (the frame before the one that saw it: it touched some time in between).
    down_at: f32,
}

/// B597: how far (448-high px) the mouse moves with the button held before a card's press is a drag, not a click.
const DRAG_CARD: f32 = 6.0;

/// A point in the view (fractions, 0..1) in the menus' centred 640×448 units (`Anchor::Centre`'s inverse).
pub(in crate::play::main_menu) fn to_menu(p: Vec2, aspect: f32, k: f32) -> [f32; 2] {
    let (share, vshare) = widescreen::menu_shares(aspect, k);
    [(p.x * 100.0 - 50.0 * (1.0 - share)) * 6.4 / share, (p.y * 100.0 - 50.0 * (1.0 - vshare)) * 4.48 / vshare]
}

/// B748: the share of the screen, each way, a finger's tap on the splash must land in to start (user 2026-11-20): a
/// grip touch on an edge or in a corner as the phone is picked up doesn't.
const SPLASH_MIDDLE: f32 = 0.75;

/// Whether `p` lies in the middle [`SPLASH_MIDDLE`] of a screen `size`, both ways.
pub(super) fn splash_middle(p: Vec2, size: Vec2) -> bool {
    let edge = size * (1.0 - SPLASH_MIDDLE) / 2.0;
    p.cmpge(edge).all() && p.cmple(size - edge).all()
}

/// The mouse, fingers and wheel → `Pending`.
#[allow(clippy::too_many_arguments)]
pub(in crate::play) fn pointer(
    window: Query<&Window, With<PrimaryWindow>>,
    (mut mouse, mut focus): (ResMut<ButtonInput<MouseButton>>, Option<MessageReader<bevy::window::WindowFocused>>),
    touches: Res<Touches>,
    mut touch_events: MessageReader<bevy::input::touch::TouchInput>,
    mut wheel: MessageReader<MouseWheel>,
    hits: Res<Hits>,
    time: Res<Time>,
    mut pending: ResMut<Pending>,
    mut st: Local<State>,
    menu: Option<Res<Menu>>,
    pinned: Option<Res<PinnedView>>,
) {
    // B964: a click that opens another window (a folder, a link) hands it the focus before the button comes up, so
    // its release never arrives: let go of every button as the focus goes (Bevy does this for keys), or the next press
    // of a button still held would never count as a fresh press
    if focus.as_mut().is_some_and(|f| f.read().any(|f| !f.focused)) {
        mouse.release_all();
    }
    let Ok(win) = window.single() else { return };
    // (its fields borrowed apart)
    let st = &mut *st;
    #[allow(unused_mut)]
    let mut size = Vec2::new(win.width().max(1.0), win.height().max(1.0));
    // the browser's touches and mouse come in the page's CSS px, which the canvas (the whole page) needn't match: a
    // phone's backing store can be smaller than CSS × devicePixelRatio (seen at half in Chrome's phone emulation)
    #[cfg(target_arch = "wasm32")]
    if let Some(css) = crate::web::page_size() {
        size = css;
    }
    // B748: the splash's tap-anywhere counts only in the middle of the whole screen
    let screen = size;
    let splash = menu.as_ref().is_some_and(|m| m.splash_open());
    // B117: measured in the view (a fixed aspect ratio's centred rect)
    // (T150: or the whole window at a pinned Menu Size, as a test sets it)
    let (off, k) = match pinned.as_deref() {
        Some(&PinnedView(k)) => (Vec2::ZERO, k),
        None => (widescreen::view(size).min, widescreen::menu_scale()),
    };
    let size = if pinned.is_some() { size } else { widescreen::in_view(size, off).0 };
    let aspect = size.x / size.y;
    let at = |p: Vec2, slop: f32| hit_at(&hits.0, (p - off) / size, aspect, k, slop);
    // B1079: a finger's taps reach every button's 44 px tap area (`tap_area`)
    let tap = |p: Vec2| super::super::tap_area::tap_at(&hits.0, (p - off) / size, aspect, k, size.y, SLOP_TOUCH);
    let mut out = |a: Option<Act>, tap: bool| pending.0.extend(a.map(|a| (a, tap)));
    let mut at_now = AT.lock().unwrap_or_else(|e| e.into_inner());
    let now = time.elapsed_secs();
    // the mouse also hovers Browse's tiles (a finger doesn't: it scrolls them)
    let mouse_hover = |a: Option<Act>| a.filter(|a| matches!(a, Act::Row(..) | Act::Cell(..) | Act::Tile(_) | Act::Wipe(_)));
    // B368: the select column under a point (its tiles or the grid round them): the wheel and drags scroll it
    let column = |a: Option<Act>| match a {
        Some(Act::Cell(p, _) | Act::Grid(p) | Act::Section(p, _) | Act::Page(p, _)) => Some(p),
        _ => None,
    };
    // B1181: where each finger lifted this frame
    let lifts: Vec<(u64, Vec2)> = touch_events.read().filter(|e| e.phase == bevy::input::touch::TouchPhase::Ended).map(|e| (e.id, e.position)).collect();
    // touch
    for t in touches.iter_just_pressed() {
        if st.finger.is_none() {
            // B1078: a finger down on a flicked list stops it, and that touch is no tap (it counts as dragged)
            let stops = st.fling.take().is_some();
            st.finger = Some((t.id(), t.position(), t.position(), stops));
            st.drag = None;
            st.down_at = now - time.delta_secs();
            *at_now = Some(((t.position() - off) / size, aspect));
            let a = tap(t.position());
            // F31a: a finger on a player card the Ready to play? screen can move: a drag carries it
            st.finger_card = match a {
                Some(act) if menu.as_ref().is_some_and(|m| matches!(m.screen, Screen::Confirm | Screen::Chars)) => menu.as_ref().and_then(|m| m.lifts_at(act)).map(|p| (p, None)),
                _ => None,
            };
            // B1078: nothing is selected as the finger goes down (it may be a drag): a tap selects as it lifts
        }
    }
    // B1078: a flicked list goes on, slowing
    let screen_now = menu.as_ref().map(|m| m.screen);
    if let Some(f) = st.fling.as_mut() {
        let (acts, going) = f.advance(time.delta_secs(), screen_now);
        for a in acts {
            out(Some(a), true);
        }
        if !going {
            st.fling = None;
        }
    }
    if let Some((id, start, last, dragged)) = st.finger.as_mut() {
        let menu_at = |c: Vec2| to_menu((c - off) / size, aspect, k);
        if let (Some(t), Some((p, carried))) = (touches.get_pressed(*id), st.finger_card.as_mut()) {
            // F31a: past `DRAG_CARD` the card follows the finger
            if *carried != Some(t.position()) && (carried.is_some() || (t.position() - *start).length() / size.y * 448.0 >= DRAG_CARD) {
                (*carried, *dragged, *last) = (Some(t.position()), true, t.position());
                out(Some(Act::Carry(*p, menu_at(*start), menu_at(t.position()))), true);
            }
        } else if let Some(t) = touches.get_pressed(*id) {
            // B1078: past the slop the press is a drag of the list under it (B368: a select column's grid scrolls,
            // up and down only), which follows the finger
            let moved = (t.position() - *start) / size.y * 448.0;
            if st.drag.is_none() && moved.length() >= fling::SLOP_DRAG {
                let target = column(at(*start, SLOP_TOUCH)).map_or(fling::Target::List, fling::Target::Column);
                st.drag = Some(fling::Drag::new(target, fling::pitch(&hits.0, target, aspect, k), moved, now, ((*start - off) / size, aspect, k)));
                *dragged = true;
            }
            if let Some(d) = st.drag.as_mut() {
                for a in d.to(moved, now) {
                    out(Some(a), true);
                }
            }
            *last = t.position();
        } else if touches.iter_just_released().chain(touches.iter_just_canceled()).any(|t| t.id() == *id) {
            // F31a: a carried card lands where the finger left it (lifted off, it goes back to its slot)
            if let Some((p, Some(_))) = st.finger_card.take() {
                let gone = touches.iter_just_canceled().any(|t| t.id() == *id);
                out(Some(Act::Land(p, menu_at(if gone { *start } else { *last }))), true);
            }
            // B1181: a lift SLOP_DRAG or more from where the finger went down is a drag (a flick, fast), never a tap,
            // even when no frame saw it move while down (down and up in one frame, or no move between)
            // (from the lift's own event: `Touches` keeps the last position it saw pressed)
            let lift = touches.iter_just_released().any(|t| t.id() == *id).then(|| lifts.iter().rev().find(|l| l.0 == *id).map(|l| l.1)).flatten();
            if let Some(end) = lift.filter(|_| !*dragged) {
                let moved = (end - *start) / size.y * 448.0;
                if moved.length() >= fling::SLOP_DRAG {
                    *dragged = true;
                    if st.finger_card.is_none() {
                        let target = column(at(*start, SLOP_TOUCH)).map_or(fling::Target::List, fling::Target::Column);
                        let mut d = fling::Drag::new(target, fling::pitch(&hits.0, target, aspect, k), moved, st.down_at, ((*start - off) / size, aspect, k));
                        for a in d.to(moved, now) {
                            out(Some(a), true);
                        }
                        st.drag = Some(d);
                    }
                }
            }
            // B1078: a drag let go while moving leaves the list going
            let lifted = touches.iter_just_released().any(|t| t.id() == *id);
            if let Some(d) = st.drag.take().filter(|_| lifted) {
                st.fling = d.release(now, screen_now);
            }
            if !*dragged && lifted {
                let a = tap(*start);
                out(a.or(hits.1.filter(|_| !splash || splash_middle(*start, screen))), true);
            }
            st.finger = None;
        } else {
            st.finger = None;
        }
    }
    if st.finger.is_none() {
        st.finger_card = None;
        st.drag = None;
    }
    if touches.iter().next().is_some() || touches.iter_just_released().next().is_some() {
        st.touched = now;
    }
    // mouse (not the browser's copy of a touch)
    if now - st.touched > 0.6 && MOUSE_IDLE.load(Ordering::Relaxed) {
        // hidden: still follow what's under it, so waking it (a compositor's stray motion as the pointer hides or shows)
        // doesn't pull the pad's or keyboard's cursor back to the row it rests on; only moving onto another row does
        if let Some(c) = win.cursor_position() {
            (st.mouse, st.hovered) = (Some(c), mouse_hover(at(c, SLOP)));
        }
        *at_now = None;
    } else if now - st.touched > 0.6 {
        let c = win.cursor_position();
        *at_now = c.map(|c| ((c - off) / size, aspect));
        // no position (the pointer left, or the compositor's leave / enter as it hides): what it was over stays, so
        // coming back to the same row doesn't select it again
        if c.is_some() && c != st.mouse {
            st.mouse = c;
            let a = c.and_then(|c| mouse_hover(at(c, SLOP)));
            // B597: a card held down doesn't move the focus about as it passes over the others
            if a != st.hovered && st.press.is_none() {
                st.hovered = a;
                out(a, false);
            }
        }
        if mouse.just_pressed(MouseButton::Left)
            && let Some(c) = c
        {
            let a = at(c, SLOP);
            // B597: a press on a card the assignment can drag waits: a drag carries it, a click is the click on release
            match a {
                Some(act) if let Some(p) = menu.as_ref().and_then(|m| m.lifts_at(act)) => st.press = Some((p, c, None)),
                _ => out(a.or(hits.1), true),
            }
        }
    }
    // B597: the held card: past `DRAG_CARD` it follows the mouse; let go, it lands (or, never moved, is the click)
    // (F31a: the Ready to play? screen's player cards too)
    let (mouse_at, on_assign) = (st.mouse, menu.as_ref().is_some_and(|m| matches!(m.screen, Screen::Assign | Screen::Confirm | Screen::Chars)));
    if let Some((p, start, carried)) = st.press.as_mut() {
        let now_at = mouse_at.unwrap_or(*start);
        let menu_at = |c: Vec2| to_menu((c - off) / size, aspect, k);
        if !mouse.pressed(MouseButton::Left) {
            if carried.is_some() {
                out(Some(Act::Land(*p, menu_at(now_at))), true);
            } else if on_assign {
                out(at(*start, SLOP).or(hits.1), true);
            }
            st.press = None;
        } else if *carried != Some(now_at) && (carried.is_some() || (now_at - *start).length() / size.y * 448.0 >= DRAG_CARD) {
            *carried = Some(now_at);
            out(Some(Act::Carry(*p, menu_at(*start), menu_at(now_at))), true);
        }
    }
    for e in wheel.read() {
        st.wheel += if e.unit == MouseScrollUnit::Line { e.y } else { e.y / 40.0 };
    }
    while st.wheel.abs() >= 1.0 {
        let up = st.wheel > 0.0;
        st.wheel -= st.wheel.signum();
        // B368: over a select column, the wheel scrolls its grid
        match st.mouse.and_then(|c| column(at(c, SLOP))) {
            Some(p) => out(Some(Act::Scroll(p, if up { -1 } else { 1 })), true),
            None => out(Some(Act::Wheel(!up)), true),
        }
    }
}
