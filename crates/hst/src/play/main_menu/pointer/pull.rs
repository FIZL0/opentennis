//! B1091: a menu list's own scroll position. A finger's drag (and the flick it leaves going) on a list that has one
//! moves the list pixel for pixel under the finger and leaves the highlight on its row; let go, the list stays where it
//! was left. The arrows still move the highlight, and the list then moves just enough to keep it in view.
//!
//! The finger's pull reaches the menu as acts (`Act::Pull`, played by `Menu::point`, which keeps the latest here); each
//! list that scrolls this way asks [`shift`] as it's drawn how far it stands, giving the shift it would have had and
//! its rows' sizes, and keeps the answer per list while the screen stays the same.

use super::*;

/// A finger pulling a list: which drag it is (one number each), where it went down (a fraction of the view, the
/// view's aspect and Menu Size, to find the list under it), how far it has gone down since it began to drag (the
/// menus' 448-high units) and the whole rows it moved since the last act (for a list with no scroll position of its
/// own: `1` the cursor a row down, `-1` up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::play::main_menu) struct Pull {
    pub drag: u64,
    pub p: Vec2,
    pub aspect: f32,
    pub k: f32,
    pub moved: f32,
    pub rows: i32,
}

/// A list a finger moved: its band on the screen, the screen, the drag that moved it, where it stood as that drag
/// began, where it stands now and the row chosen when it last looked.
struct Held {
    key: [u32; 4],
    screen: Screen,
    drag: u64,
    base: f32,
    shift: f32,
    sel: usize,
    /// When it was last drawn: a list not drawn for a moment (its screen left and come back to) is the cursor's again.
    seen: bevy::platform::time::Instant,
}

/// How long (s) a moved list may go undrawn before it's the cursor's again.
const GONE: f32 = 0.5;

/// The latest pull (on its screen) and the lists moved.
struct Store {
    pull: Option<(Screen, Pull)>,
    lists: Vec<Held>,
    /// The last drag a list took (each takes one list, once).
    taken: u64,
}

// (the menu plays the acts and draws on two systems; a test plays and draws on its own thread, beside other tests)
#[cfg(not(test))]
static STORE: std::sync::Mutex<Store> = std::sync::Mutex::new(Store { pull: None, lists: Vec::new(), taken: 0 });
#[cfg(test)]
thread_local! {
    static STORE: std::cell::RefCell<Store> = const { std::cell::RefCell::new(Store { pull: None, lists: Vec::new(), taken: 0 }) };
}

fn with<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    #[cfg(not(test))]
    return f(&mut STORE.lock().unwrap_or_else(|e| e.into_inner()));
    #[cfg(test)]
    STORE.with(|s| f(&mut s.borrow_mut()))
}

/// A drag's number, new for each.
pub(super) fn next_gen() -> u64 {
    static GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    GEN.fetch_add(1, Ordering::Relaxed)
}

/// Whether screen `s` has lists that keep a scroll position of their own (the others step their cursor a row per
/// row's height the finger goes, B1078).
pub(in crate::play::main_menu) fn own_scroll(s: Screen) -> bool {
    matches!(s, Screen::Main | Screen::Display | Screen::Graphics | Screen::Advanced | Screen::Sound | Screen::ModSettings | Screen::TouchControls | Screen::Gameplay)
}

/// The finger's pull on screen `s`.
pub(in crate::play::main_menu) fn pulled(s: Screen, p: Pull) {
    with(|st| st.pull = Some((s, p)));
}

/// B1112: screen `s`'s lists go back to following their cursor (what they show changed: a finger's old place is gone).
pub(in crate::play::main_menu) fn forget(s: Screen) {
    with(|st| st.lists.retain(|h| h.screen != s));
}

/// A list that can scroll: its band (as drawn, placed by `anchor`), list units per menu unit, the furthest it
/// scrolls, its room and its chosen row's top and foot (list units).
pub(in crate::play::main_menu) struct List {
    pub band: [f32; 4],
    pub anchor: Anchor,
    pub per: f32,
    pub end: f32,
    pub room: f32,
    pub sel: (usize, f32, f32),
}

/// How far list `l` on screen `s` (none: a list with no scroll position of its own) stands scrolled: `normal`, the
/// shift its cursor gives it, until a finger pulls it; then where the finger leaves it, moved only to keep the chosen
/// row in view when the cursor moves.
pub(in crate::play::main_menu) fn shift(s: Option<Screen>, l: &List, normal: f32) -> f32 {
    let Some(s) = s else { return normal };
    with(|st| {
        let now = bevy::platform::time::Instant::now();
        st.lists.retain(|h| h.screen == s && now.duration_since(h.seen).as_secs_f32() < GONE);
        if st.pull.is_some_and(|(ps, _)| ps != s) {
            st.pull = None;
        }
        let key = l.band.map(f32::to_bits);
        let pull = st.pull.map(|p| p.1);
        // a new drag starting on this list takes it from where it stands
        if let Some(p) = pull
            && p.drag != st.taken
            && hit_at(&[Hit { rect: l.band, anchor: l.anchor, act: Act::Wheel(false) }], p.p, p.aspect, p.k, 0.0).is_some()
        {
            let base = st.lists.iter().find(|h| h.key == key).map_or(normal, |h| h.shift);
            st.lists.retain(|h| h.key != key);
            st.lists.push(Held { key, screen: s, drag: p.drag, base, shift: base, sel: l.sel.0, seen: now });
            st.taken = p.drag;
        }
        let Some(h) = st.lists.iter_mut().find(|h| h.key == key) else { return normal };
        let moved = pull.filter(|p| p.drag == h.drag).map(|p| p.moved * l.per);
        let end = l.end.max(0.0);
        let mut at = moved.map_or(h.shift, |m| h.base - m).clamp(0.0, end);
        // held at an end: the finger turning back moves it at once
        if let Some(m) = moved {
            h.base = at + m;
        }
        let (sel, top, foot) = l.sel;
        if sel != h.sel {
            // the cursor moved: just enough to show its row
            if top < at {
                at = top;
            } else if foot > at + l.room {
                at = foot - l.room;
            }
            at = at.clamp(0.0, end);
            h.sel = sel;
            if let Some(m) = moved {
                h.base = at + m;
            }
        }
        (h.shift, h.seen) = (at, now);
        at
    })
}
