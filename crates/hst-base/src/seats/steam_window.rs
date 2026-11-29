//! B787: started by Steam on a Wayland desktop, the window opens on XWayland, so Steam applies the game's controller
//! layout (it only sees X11 windows as the game's).

use bevy::prelude::*;

/// B787: whether a game Steam started, on a Wayland desktop that also runs XWayland, opens its window through X11.
/// Steam picks the Steam Input layout for the window it sees focused, and it only sees X11 windows: a Wayland window
/// counts as the desktop, so the Steam Controller keeps the Desktop layout (mouse and keys) and Steam's virtual pad gets
/// nothing. `var` reads the environment; `HST_WAYLAND=1` keeps Wayland.
pub(crate) fn steam_wants_x11(var: impl Fn(&str) -> Option<String>) -> bool {
    let set = |k: &str| var(k).is_some_and(|v| !v.is_empty());
    cfg!(target_os = "linux")
        && (set("SteamGameId") || set("SteamAppId"))
        && set("DISPLAY")
        && (set("WAYLAND_DISPLAY") || set("WAYLAND_SOCKET"))
        && var("HST_WAYLAND").as_deref() != Some("1")
}

/// Whether `x11_for_steam_input` switched the window to X11 (logged once the logger is up).
static TO_X11: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// B787: drops the Wayland variables when `steam_wants_x11`, so the window opens on XWayland, where Steam sees it as the
/// game's and applies its controller layout. Call first thing in `main`, before any other thread exists.
pub fn x11_for_steam_input() {
    if steam_wants_x11(|k| std::env::var(k).ok()) {
        for k in ["WAYLAND_DISPLAY", "WAYLAND_SOCKET"] {
            // SAFETY: the caller runs this before any other thread exists
            unsafe { std::env::remove_var(k) };
        }
        TO_X11.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Logs, once the logger is up, that `x11_for_steam_input` moved the window to X11.
pub fn plugin(_app: &mut App) {
    if TO_X11.load(std::sync::atomic::Ordering::Relaxed) {
        info!("pads: started by Steam on Wayland: window on X11 so Steam applies its controller layout (HST_WAYLAND=1 keeps Wayland)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x11_only_for_steam_on_wayland_with_xwayland() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string());
        let steam = &[("SteamGameId", "12662664947105267712"), ("DISPLAY", ":0"), ("WAYLAND_DISPLAY", "wayland-1")];
        assert_eq!(steam_wants_x11(env(steam)), cfg!(target_os = "linux"));
        // not from Steam, no XWayland, already X11, or kept on Wayland on purpose
        assert!(!steam_wants_x11(env(&[("DISPLAY", ":0"), ("WAYLAND_DISPLAY", "wayland-1")])));
        assert!(!steam_wants_x11(env(&[("SteamGameId", "1"), ("WAYLAND_DISPLAY", "wayland-1")])));
        assert!(!steam_wants_x11(env(&[("SteamGameId", "1"), ("DISPLAY", ":0")])));
        assert!(!steam_wants_x11(env(&[("SteamGameId", "1"), ("DISPLAY", ":0"), ("WAYLAND_DISPLAY", "w"), ("HST_WAYLAND", "1")])));
    }
}
