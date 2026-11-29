//! B786: which of Steam's virtual pads (Valve 0x28de/0x11ff, "Microsoft X-Box 360 pad N") are read. Steam makes one
//! for every controller it handles. For a pad the system also sees itself (a GuliKit, an Xbox pad) it is a mirror and
//! would give that controller two seats; for the Steam Controller (the 2026 puck 0x28de/0x1304 has no gamepad node of
//! its own, only keyboard/mouse ones) it is the controller's only gamepad. A virtual pad is read when it can be the only
//! path to a controller (a Valve controller is connected with no gamepad of its own, or no other pad is there at all)
//! and its presses aren't another pad's: its first press is checked against the other pads' presses a few frames
//! either side and it becomes a mirror (not read while the pad it copies may be there) or a controller of its own.

use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
use bevy::prelude::*;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

/// Steam's virtual pad.
pub(super) const VIRTUAL: (u16, u16) = (0x28de, 0x11ff);

/// Frames after a virtual pad's first press in which the same button on another pad still makes it a mirror (Steam
/// relays a pad's report a few milliseconds after the system has it, so a press can straddle a frame).
const WINDOW: u64 = 3;

/// What a virtual pad turned out to be.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    /// Not pressed yet.
    Unknown,
    /// Its first press (at this frame, these buttons) matched no other pad yet.
    Pending { at: u64 },
    /// Steam's copy of another pad: not read (until no other pad is left).
    Mirror,
    /// A controller of its own (the Steam Controller): read.
    Own,
}

/// One pad as the classifier sees it in a frame.
pub(crate) struct View<'a, K> {
    pub key: K,
    pub virtual_pad: bool,
    pub just_pressed: &'a HashSet<GamepadButton>,
}

/// The virtual pads' kinds across frames, and the buttons their pending first presses wait on.
pub(crate) struct Classifier<K> {
    kinds: HashMap<K, Kind>,
    waiting: HashMap<K, HashSet<GamepadButton>>,
    /// The other pads' presses in the last `WINDOW` frames (frame, button).
    recent: Vec<(u64, GamepadButton)>,
}

impl<K: Copy + Eq + std::hash::Hash> Default for Classifier<K> {
    fn default() -> Self {
        Self { kinds: HashMap::new(), waiting: HashMap::new(), recent: Vec::new() }
    }
}

impl<K: Copy + Eq + std::hash::Hash> Classifier<K> {
    /// One frame: updates every virtual pad's kind from its presses and the other pads'; pads gone are forgotten.
    pub fn step(&mut self, frame: u64, pads: &[View<K>]) {
        let live: HashSet<K> = pads.iter().map(|p| p.key).collect();
        self.kinds.retain(|k, _| live.contains(k));
        self.waiting.retain(|k, _| live.contains(k));
        let real: Vec<&View<K>> = pads.iter().filter(|p| !p.virtual_pad).collect();
        let pressed_now: HashSet<GamepadButton> = real.iter().flat_map(|p| p.just_pressed.iter().copied()).collect();
        self.recent.retain(|(at, _)| at + WINDOW >= frame);
        self.recent.extend(pressed_now.iter().map(|b| (frame, *b)));
        for p in pads.iter().filter(|p| p.virtual_pad) {
            let kind = self.kinds.entry(p.key).or_insert(Kind::Unknown);
            match *kind {
                // nothing else to mirror: it's the only way that controller's input gets here
                Kind::Unknown | Kind::Pending { .. } | Kind::Mirror if real.is_empty() => {
                    *kind = Kind::Own;
                    self.waiting.remove(&p.key);
                }
                Kind::Unknown if !p.just_pressed.is_empty() => {
                    if self.recent.iter().any(|(_, b)| p.just_pressed.contains(b)) {
                        *kind = Kind::Mirror;
                    } else {
                        *kind = Kind::Pending { at: frame };
                        self.waiting.insert(p.key, p.just_pressed.clone());
                    }
                }
                Kind::Pending { at } => {
                    let buttons = self.waiting.get(&p.key);
                    if buttons.is_some_and(|bs| bs.iter().any(|b| pressed_now.contains(b))) {
                        *kind = Kind::Mirror;
                        self.waiting.remove(&p.key);
                    } else if frame > at + WINDOW {
                        *kind = Kind::Own;
                        self.waiting.remove(&p.key);
                    }
                }
                _ => {}
            }
        }
    }

    /// The virtual pads found to be controllers of their own.
    pub fn own(&self) -> impl Iterator<Item = K> + '_ {
        self.kinds.iter().filter(|(_, k)| **k == Kind::Own).map(|(k, _)| *k)
    }

    #[cfg(test)]
    pub fn kind(&self, k: K) -> Option<Kind> {
        self.kinds.get(&k).copied()
    }
}

/// Whether a Valve controller with no gamepad of its own is connected: one of the HID devices `hid` (`BUS:VID:PID`
/// names, as in /sys/bus/hid/devices) is a Valve controller (product 0x1100–0x13ff: the Steam Controllers, their
/// dongles and pucks, the Steam Deck; not Steam's virtual pad 0x11ff) that no pad in `pads` (vendor, product) is.
pub(crate) fn valve_unmatched(hid: &[String], pads: &[(u16, u16)]) -> bool {
    let hex = |s: &str| u16::from_str_radix(s, 16).ok();
    hid.iter()
        .filter_map(|n| {
            let mut f = n.split(['.', ':']);
            let (_bus, v, p) = (f.next()?, hex(f.next()?)?, hex(f.next()?)?);
            Some((v, p))
        })
        .any(|(v, p)| v == 0x28de && (0x1100..=0x13ff).contains(&p) && (v, p) != VIRTUAL && !pads.contains(&(v, p)))
}

/// The HID devices' names (Linux; nothing elsewhere, where Steam's virtual pads aren't seen this way).
fn hid_devices() -> Vec<String> {
    std::fs::read_dir("/sys/bus/hid/devices").map(|d| d.flatten().filter_map(|e| e.file_name().into_string().ok()).collect()).unwrap_or_default()
}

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

/// The virtual pads read this frame, by their `Gamepad`'s address (`readable` only gets the `Gamepad`). Refreshed in
/// `PreUpdate` right after the input systems, before anything reads a pad.
pub(super) static OWN: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// Logs what Steam passed (P: both launch paths) and every pad that connects, then classifies Steam's virtual pads
/// each frame.
pub fn plugin(app: &mut App) {
    let env = |k: &str| std::env::var(k).unwrap_or_else(|_| "-".into());
    info!(
        "pads: SDL_GAMECONTROLLER_IGNORE_DEVICES={} SDL_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT={} SteamAppId={} SteamGameId={} SteamEnv={}",
        env("SDL_GAMECONTROLLER_IGNORE_DEVICES"),
        env("SDL_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT"),
        env("SteamAppId"),
        env("SteamGameId"),
        env("SteamEnv")
    );
    if TO_X11.load(std::sync::atomic::Ordering::Relaxed) {
        info!("pads: started by Steam on Wayland: window on X11 so Steam applies its controller layout (HST_WAYLAND=1 keeps Wayland)");
    }
    app.add_systems(PreUpdate, classify.after(bevy::input::InputSystems));
}

#[derive(Default)]
struct State {
    classifier: Classifier<Entity>,
    frame: u64,
    hid: Vec<String>,
    scanned: Option<u64>,
}

fn classify(mut state: Local<State>, mut connections: MessageReader<GamepadConnectionEvent>, pads: Query<(Entity, &Gamepad)>) {
    let state = &mut *state;
    state.frame += 1;
    let mut changed = false;
    for c in connections.read() {
        changed = true;
        match &c.connection {
            GamepadConnection::Connected { name, vendor_id, product_id } => {
                info!("pads: connected {name:?} {:04x}:{:04x}", vendor_id.unwrap_or(0), product_id.unwrap_or(0))
            }
            GamepadConnection::Disconnected => info!("pads: disconnected {}", c.gamepad),
        }
    }
    let ids = |g: &Gamepad| (g.vendor_id().unwrap_or(0), g.product_id().unwrap_or(0));
    let virtuals = pads.iter().filter(|(_, g)| ids(g) == VIRTUAL).count();
    if virtuals == 0 {
        OWN.lock().unwrap().clear();
        return;
    }
    // the HID list only matters while a virtual pad is there: on a connection, and every few seconds for one that
    // pairs to a puck already plugged in
    if changed || state.scanned.is_none_or(|at| state.frame >= at + 300) {
        state.hid = hid_devices();
        state.scanned = Some(state.frame);
    }
    let all: Vec<(u16, u16)> = pads.iter().map(|(_, g)| ids(g)).collect();
    let sets: Vec<(Entity, bool, HashSet<GamepadButton>)> = pads.iter().map(|(e, g)| (e, ids(g) == VIRTUAL, g.get_just_pressed().copied().collect())).collect();
    let views: Vec<View<Entity>> = sets.iter().map(|(e, v, j)| View { key: *e, virtual_pad: *v, just_pressed: j }).collect();
    let before: HashSet<Entity> = state.classifier.own().collect();
    state.classifier.step(state.frame, &views);
    for e in state.classifier.own().filter(|e| !before.contains(e)) {
        info!("pads: Steam virtual pad {e} is a controller of its own");
    }
    let open = valve_unmatched(&state.hid, &all) || all.iter().all(|id| *id == VIRTUAL);
    let own: HashSet<Entity> = state.classifier.own().collect();
    let mut list = OWN.lock().unwrap();
    list.clear();
    if open {
        list.extend(pads.iter().filter(|(e, _)| own.contains(e)).map(|(_, g)| g as *const Gamepad as usize));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use GamepadButton::{East, South, Start};

    fn set(bs: &[GamepadButton]) -> HashSet<GamepadButton> {
        bs.iter().copied().collect()
    }

    /// Frame by frame: (key, virtual, held (for reading only), just pressed).
    fn run(c: &mut Classifier<u8>, frames: &[&[(u8, bool, &[GamepadButton], &[GamepadButton])]]) {
        for (f, pads) in frames.iter().enumerate() {
            let sets: Vec<_> = pads.iter().map(|(k, v, _, j)| (*k, *v, set(j))).collect();
            let views: Vec<_> = sets.iter().map(|(k, v, j)| View { key: *k, virtual_pad: *v, just_pressed: j }).collect();
            c.step(f as u64, &views);
        }
    }

    #[test]
    fn alone_virtual_pad_is_own() {
        let mut c = Classifier::default();
        run(&mut c, &[&[(0, true, &[], &[])]]);
        assert_eq!(c.kind(0), Some(Kind::Own));
    }

    /// The puck's pad (1) and a GuliKit (2) with its Steam mirror (3): one seat per physical pad.
    #[test]
    fn mirror_and_steam_controller_told_apart() {
        let mut c = Classifier::default();
        let idle: &[(u8, bool, &[GamepadButton], &[GamepadButton])] = &[(1, true, &[], &[]), (2, false, &[], &[]), (3, true, &[], &[])];
        run(
            &mut c,
            &[
                idle,
                // the GuliKit presses Start; its mirror a frame later
                &[(1, true, &[], &[]), (2, false, &[Start], &[Start]), (3, true, &[], &[])],
                &[(1, true, &[], &[]), (2, false, &[Start], &[]), (3, true, &[Start], &[Start])],
                // the Steam Controller presses South alone
                &[(1, true, &[South], &[South]), (2, false, &[], &[]), (3, true, &[], &[])],
                idle,
                idle,
                idle,
                idle,
            ],
        );
        assert_eq!(c.kind(3), Some(Kind::Mirror));
        assert_eq!(c.kind(1), Some(Kind::Own));
        assert_eq!(c.own().collect::<Vec<_>>(), [1]);
    }

    /// A mirror whose press lands a frame before the real pad's still is one.
    #[test]
    fn mirror_ahead_of_its_pad() {
        let mut c = Classifier::default();
        run(&mut c, &[&[(2, false, &[], &[]), (3, true, &[East], &[East])], &[(2, false, &[East], &[East]), (3, true, &[East], &[])]]);
        assert_eq!(c.kind(3), Some(Kind::Mirror));
    }

    /// The Steam Controller pressing a button a GuliKit holds isn't a mirror; a mirror left alone is read.
    #[test]
    fn held_button_and_lone_mirror() {
        let mut c = Classifier::default();
        let held: &[(u8, bool, &[GamepadButton], &[GamepadButton])] = &[(1, true, &[], &[]), (2, false, &[South], &[])];
        run(&mut c, &[&[(1, true, &[], &[]), (2, false, &[South], &[South])], held, held, held, held, &[(1, true, &[South], &[South]), (2, false, &[South], &[])], held, held, held, held]);
        assert_eq!(c.kind(1), Some(Kind::Own));
        let mut c = Classifier::default();
        run(&mut c, &[&[(2, false, &[East], &[East]), (3, true, &[East], &[East])], &[(3, true, &[], &[])]]);
        assert_eq!(c.kind(3), Some(Kind::Own));
    }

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

    #[test]
    fn valve_controller_without_its_own_pad() {
        let hid = ["0003:28DE:1304.0002".to_string(), "0003:31E3:1402.0008".into()];
        assert!(valve_unmatched(&hid, &[(0x28de, 0x11ff)]));
        assert!(!valve_unmatched(&hid[1..], &[]));
        // a Steam Controller the kernel drives itself has its own pad
        let wired = ["0003:28DE:1102.0001".to_string()];
        assert!(!valve_unmatched(&wired, &[(0x28de, 0x1102)]));
        // a headset or base station isn't a controller
        assert!(!valve_unmatched(&["0003:28DE:2101.0001".to_string()], &[]));
    }
}
