//! What drives a player seat and which gamepads are read at all (`play::controls` re-exports both): here, below the
//! match, for `Args` and the chat (P60).

use bevy::prelude::*;

mod steam_pads;
pub use steam_pads::plugin as steam_pads;
pub use steam_pads::x11_for_steam_input;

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

/// Whether the app reads this pad. Under Steam Input, Steam lists the physical pads it stands in for in
/// `SDL_GAMECONTROLLER_IGNORE_DEVICES` (`0xVID/0xPID,…`); those are skipped so only Steam's virtual pad, with the
/// player's Steam/Big Picture layout, drives the game. Outside Steam Input, Steam's background virtual pads (Valve
/// 0x28de/0x11ff) mirror real ones and are skipped instead, unless one is a controller of its own (B786, `steam_pads`:
/// the Steam Controller has no other gamepad). Steam listing its own virtual pad is treated the same way.
/// `--shot` and `HST_MENU` runs (P62) read no pad at all: the agents' virtual pads (`tools/vpad.py`) would otherwise
/// join seats and move menus in the screenshots.
pub fn readable(g: &Gamepad) -> bool {
    if IGNORE.load(std::sync::atomic::Ordering::Relaxed) {
        return false;
    }
    static IGNORED: std::sync::OnceLock<Option<Vec<(u16, u16)>>> = std::sync::OnceLock::new();
    let ignored = IGNORED.get_or_init(|| std::env::var("SDL_GAMECONTROLLER_IGNORE_DEVICES").ok().map(|v| ignore_list(&v)));
    let id = (g.vendor_id().unwrap_or(0), g.product_id().unwrap_or(0));
    pick(id, ignored.as_deref(), || steam_pads::OWN.lock().unwrap().contains(&(g as *const Gamepad as usize)))
}

/// B786: `readable` for a pad `id` (vendor, product) given Steam's ignore list, if any. Steam's virtual pad is read
/// when Steam didn't list it, or else when `own` says it is a controller of its own (`steam_pads`: the Steam
/// Controller, whose only gamepad it is), not a copy of a pad the system has.
fn pick(id: (u16, u16), ignored: Option<&[(u16, u16)]>, own: impl FnOnce() -> bool) -> bool {
    let listed = ignored.is_some_and(|list| list.contains(&id));
    if id == steam_pads::VIRTUAL && (ignored.is_none() || listed) {
        return own();
    }
    !listed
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
    app.add_systems(PreUpdate, drop_keys.before(bevy::input::InputSystems));
}

/// The window's key presses, dropped before the input systems turn them into `ButtonInput`/text.
fn drop_keys(mut keys: ResMut<Messages<bevy::input::keyboard::KeyboardInput>>) {
    keys.clear();
}

/// `SDL_GAMECONTROLLER_IGNORE_DEVICES`' `0xVID/0xPID` pairs; malformed entries are dropped.
fn ignore_list(v: &str) -> Vec<(u16, u16)> {
    let hex = |s: &str| u16::from_str_radix(s.trim().trim_start_matches("0x").trim_start_matches("0X"), 16).ok();
    v.split(',').filter_map(|e| e.split_once('/')).filter_map(|(a, b)| Some((hex(a)?, hex(b)?))).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn steam_ignore_list() {
        assert_eq!(super::ignore_list("0x045e/0x028e,0x054C/0x09cc,,junk,0x28de/"), [(0x045e, 0x028e), (0x054c, 0x09cc)]);
    }

    /// B786: Steam's virtual pad outside Steam Input, and under it whether or not Steam lists it.
    #[test]
    fn steam_virtual_pad_pick() {
        let (v, guli, xbox) = ((0x28de, 0x11ff), (0x0079, 0x181c), (0x045e, 0x028e));
        // outside Steam: a mirror is skipped, the Steam Controller's own pad read, other pads always
        assert!(!super::pick(v, None, || false));
        assert!(super::pick(v, None, || true));
        assert!(super::pick(guli, None, || false));
        // Steam Input on: the physical pads it lists are skipped, its virtual pads read
        let list = [guli, xbox];
        assert!(!super::pick(guli, Some(&list), || true));
        assert!(super::pick(v, Some(&list), || false));
        // Steam lists its own virtual pad (Steam Input off): only the Steam Controller's
        let list = [v, guli];
        assert!(!super::pick(v, Some(&list), || false));
        assert!(super::pick(v, Some(&list), || true));
        assert!(!super::pick(guli, Some(&list), || true));
    }
}
