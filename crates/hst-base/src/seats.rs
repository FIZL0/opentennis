//! What drives a player seat and which gamepads are read at all (`play::controls` re-exports both): here, below the
//! match, for `Args` and the chat (P60).

use bevy::prelude::*;

mod steam_window;
pub use steam_window::plugin as steam_window;
pub use steam_window::x11_for_steam_input;

/// What drives one player seat (`--pads`, from the main menu's controller assignment): the keyboard or a gamepad (an
/// index into the sorted pad list).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seat {
    Keys,
    Pad(usize),
}

impl Seat {
    /// `k` the keyboard, a number a gamepad, anything else (`-`) the computer.
    pub fn parse(s: &str) -> Option<Seat> {
        match s.trim() {
            "k" => Some(Seat::Keys),
            n => n.parse().ok().map(Seat::Pad),
        }
    }

    /// `--pads` for seats 1P..4P (`-` the computer).
    pub fn flag(seats: &[Option<Seat>]) -> String {
        let one = |s: &Option<Seat>| match s {
            Some(Seat::Keys) => "k".to_string(),
            Some(Seat::Pad(n)) => n.to_string(),
            None => "-".into(),
        };
        seats.iter().map(one).collect::<Vec<_>>().join(",")
    }
}

/// Whether the app reads this pad: every connected one, except in `--shot` and `HST_MENU` runs (P62), which read no pad
/// at all (the agents' virtual pads, `tools/vpad.py`, would otherwise join seats and move menus in the screenshots).
/// Which pads exist is the pad backend's call (B788: SDL on the desktops, which follows Steam's ignore list and skips
/// Steam's mirrors of real pads by itself).
pub fn readable(_: &Gamepad) -> bool {
    // B891: a bug-report replay's pads are the recording's (it starts no pad backend), read in a `--shot` run too
    !IGNORE.load(std::sync::atomic::Ordering::Relaxed) || crate::bug_record::replaying()
}

/// B656: the on-screen pad (`touch_pad.rs`, `web/touch.js`) holds a seat: it pressed Start on the splash or sits in
/// one of the menus' seats. It then stays beside a real controller, which joins as the next player, instead of
/// giving the real one its place (B247). The menus set it; it carries through the match they start.
pub fn hold_touch(on: bool) {
    if TOUCH_HELD.swap(on, std::sync::atomic::Ordering::Relaxed) != on {
        #[cfg(target_arch = "wasm32")]
        crate::web::touch_held(on);
    }
}

/// `hold_touch`'s last word.
pub fn touch_held() -> bool {
    TOUCH_HELD.load(std::sync::atomic::Ordering::Relaxed)
}

static TOUCH_HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Set by `ignore_input`: no pad is `readable`.
static IGNORE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// P62: an unattended `--shot`/`HST_MENU` run reads no gamepad and no real key; `HST_KEYS` (which presses keys in
/// `ButtonInput` itself, after this) still drives it.
pub fn ignore_input(app: &mut App) {
    IGNORE.store(true, std::sync::atomic::Ordering::Relaxed);
    app.add_systems(PreUpdate, drop_keys.in_set(DropKeys).before(bevy::input::InputSystems));
}

/// T35: where the real keys are dropped (by `ignore_input` and `drop_real_keys`, either or both), for a replay's keys
/// to go in after.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct DropKeys;

/// T35: a bug recording's replay (`bug_record`) reads no real key either, only the recording's; the pads it reads
/// are the recording's because no pad backend starts.
pub fn drop_real_keys(app: &mut App) {
    app.add_systems(PreUpdate, drop_keys.in_set(DropKeys).before(bevy::input::InputSystems));
}

/// The window's key presses, dropped before the input systems turn them into `ButtonInput`/text.
fn drop_keys(mut keys: ResMut<Messages<bevy::input::keyboard::KeyboardInput>>) {
    keys.clear();
}
