//! B1042: the `system-sdl2` build's pads, through the system's own SDL2 (`libSDL2-2.0.so.0`, opened at start) in place
//! of the built-in SDL3. For handheld firmwares (PortMaster on ArkOS, AmberELEC, ROCKNIX, muOS, Knulli) whose controller
//! mappings are written for their SDL2: the launcher hands them over (`SDL_GAMECONTROLLERCONFIG`), and SDL2 reads them.
//!
//! The calls `sdl_pad.rs` makes are here under SDL3's names and types, done with SDL2's game-controller API, so the
//! pad code above stays one copy for both builds. Only what that code uses is here. The library is opened at run time,
//! not linked: SDL2 and the static SDL3 (still built, never called in this build) share function names, and a link-time
//! `SDL2` could bind SDL3's copies. No SDL2 on the system: SDL doesn't start, the game runs without pads (with a warning).
//!
//! The differences from SDL3 this covers: SDL2 announces a new pad by its device index (here turned into its instance
//! id, which every other event carries, as SDL3 does), opens a pad by index (found here from the id), reports success as
//! 0 rather than true, and by default names Nintendo pads' buttons by label (turned off here: buttons are by position,
//! as SDL3 has them). The button and axis numbers are SDL3's for every button and axis SDL2 has.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

use std::ffi::{CString, c_char, c_int, c_void};
use std::sync::OnceLock;

use bevy::input::gamepad::GamepadInput;

use super::{Event, axis, button};

pub type SDL_Gamepad = c_void;

/// SDL3's instance id (SDL2's is the same number, signed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SDL_JoystickID(pub u32);

/// A pad's GUID: the kind of pad.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SDL_GUID {
    pub data: [u8; 16],
}

/// A gamepad button by SDL3's number (SDL2 numbers its buttons the same, up to its last, the touchpad click).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SDL_GamepadButton(pub i32);
pub const SDL_GAMEPAD_BUTTON_SOUTH: SDL_GamepadButton = SDL_GamepadButton(0);
pub const SDL_GAMEPAD_BUTTON_EAST: SDL_GamepadButton = SDL_GamepadButton(1);
pub const SDL_GAMEPAD_BUTTON_WEST: SDL_GamepadButton = SDL_GamepadButton(2);
pub const SDL_GAMEPAD_BUTTON_NORTH: SDL_GamepadButton = SDL_GamepadButton(3);
pub const SDL_GAMEPAD_BUTTON_BACK: SDL_GamepadButton = SDL_GamepadButton(4);
pub const SDL_GAMEPAD_BUTTON_GUIDE: SDL_GamepadButton = SDL_GamepadButton(5);
pub const SDL_GAMEPAD_BUTTON_START: SDL_GamepadButton = SDL_GamepadButton(6);
pub const SDL_GAMEPAD_BUTTON_LEFT_STICK: SDL_GamepadButton = SDL_GamepadButton(7);
pub const SDL_GAMEPAD_BUTTON_RIGHT_STICK: SDL_GamepadButton = SDL_GamepadButton(8);
pub const SDL_GAMEPAD_BUTTON_LEFT_SHOULDER: SDL_GamepadButton = SDL_GamepadButton(9);
pub const SDL_GAMEPAD_BUTTON_RIGHT_SHOULDER: SDL_GamepadButton = SDL_GamepadButton(10);
pub const SDL_GAMEPAD_BUTTON_DPAD_UP: SDL_GamepadButton = SDL_GamepadButton(11);
pub const SDL_GAMEPAD_BUTTON_DPAD_DOWN: SDL_GamepadButton = SDL_GamepadButton(12);
pub const SDL_GAMEPAD_BUTTON_DPAD_LEFT: SDL_GamepadButton = SDL_GamepadButton(13);
pub const SDL_GAMEPAD_BUTTON_DPAD_RIGHT: SDL_GamepadButton = SDL_GamepadButton(14);
pub const SDL_GAMEPAD_BUTTON_MISC1: SDL_GamepadButton = SDL_GamepadButton(15);
#[cfg(test)]
pub const SDL_GAMEPAD_BUTTON_LEFT_PADDLE1: SDL_GamepadButton = SDL_GamepadButton(17);
/// SDL2's button count (`SDL_CONTROLLER_BUTTON_MAX`): SDL3's MISC2 and on aren't in SDL2.
pub const SDL_GAMEPAD_BUTTON_COUNT: SDL_GamepadButton = SDL_GamepadButton(21);

/// A gamepad axis by SDL3's number (the same in SDL2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SDL_GamepadAxis(pub i32);
pub const SDL_GAMEPAD_AXIS_LEFTX: SDL_GamepadAxis = SDL_GamepadAxis(0);
pub const SDL_GAMEPAD_AXIS_LEFTY: SDL_GamepadAxis = SDL_GamepadAxis(1);
pub const SDL_GAMEPAD_AXIS_RIGHTX: SDL_GamepadAxis = SDL_GamepadAxis(2);
pub const SDL_GAMEPAD_AXIS_RIGHTY: SDL_GamepadAxis = SDL_GamepadAxis(3);
pub const SDL_GAMEPAD_AXIS_LEFT_TRIGGER: SDL_GamepadAxis = SDL_GamepadAxis(4);
pub const SDL_GAMEPAD_AXIS_RIGHT_TRIGGER: SDL_GamepadAxis = SDL_GamepadAxis(5);

pub const SDL_INIT_GAMEPAD: u32 = 0x2000; // SDL2's SDL_INIT_GAMECONTROLLER
pub const SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS: *const c_char = c"SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS".as_ptr();
pub const SDL_HINT_NO_SIGNAL_HANDLERS: *const c_char = c"SDL_NO_SIGNAL_HANDLERS".as_ptr();
pub const SDL_HINT_APP_NAME: *const c_char = c"SDL_APP_NAME".as_ptr();
const SDL_HINT_GAMECONTROLLER_USE_BUTTON_LABELS: *const c_char = c"SDL_GAMECONTROLLER_USE_BUTTON_LABELS".as_ptr();

// SDL2's game-controller events and their layouts (SDL_events.h; SDL2's ABI is frozen)
const SDL_CONTROLLERAXISMOTION: u32 = 0x650;
const SDL_CONTROLLERBUTTONDOWN: u32 = 0x651;
const SDL_CONTROLLERBUTTONUP: u32 = 0x652;
const SDL_CONTROLLERDEVICEADDED: u32 = 0x653;
const SDL_CONTROLLERDEVICEREMOVED: u32 = 0x654;

#[repr(C)]
#[derive(Clone, Copy)]
struct DeviceEvent {
    r#type: u32,
    timestamp: u32,
    /// the device index for ADDED, the instance id otherwise
    which: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ButtonEvent {
    r#type: u32,
    timestamp: u32,
    which: i32,
    button: u8,
    state: u8,
    padding: [u8; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct AxisEvent {
    r#type: u32,
    timestamp: u32,
    which: i32,
    axis: u8,
    padding: [u8; 3],
    value: i16,
    padding4: u16,
}

/// SDL2's `SDL_Event`: 56 bytes, 8-aligned.
#[repr(C)]
union SdlEvent {
    r#type: u32,
    cdevice: DeviceEvent,
    cbutton: ButtonEvent,
    caxis: AxisEvent,
    padding: [u64; 7],
}

#[repr(C)]
struct SdlVersion {
    major: u8,
    minor: u8,
    patch: u8,
}

/// Declares the SDL2 functions used, as a table of function pointers looked up in the opened library.
macro_rules! api {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        struct Api {
            _lib: libloading::Library,
            /// SDL2 2.0.9 and later: an older SDL2 still reads pads, without rumble
            rumble: Option<unsafe extern "C" fn(*mut SDL_Gamepad, u16, u16, u32) -> c_int>,
            $($name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
        }

        impl Api {
            /// SAFETY: `lib` is SDL2, so each name is the SDL2 function of that signature
            unsafe fn load(lib: libloading::Library) -> Result<Api, libloading::Error> {
                unsafe {
                    Ok(Api {
                        $($name: *lib.get(concat!(stringify!($name), "\0").as_bytes())?,)*
                        rumble: lib.get(b"SDL_GameControllerRumble\0").ok().map(|f| *f),
                        _lib: lib,
                    })
                }
            }
        }
    };
}

api! {
    SDL_SetHint: fn(*const c_char, *const c_char) -> c_int;
    SDL_Init: fn(u32) -> c_int;
    SDL_GetError: fn() -> *const c_char;
    SDL_GetVersion: fn(*mut SdlVersion);
    SDL_PollEvent: fn(*mut SdlEvent) -> c_int;
    SDL_NumJoysticks: fn() -> c_int;
    SDL_JoystickGetDeviceInstanceID: fn(c_int) -> i32;
    SDL_JoystickGetDeviceGUID: fn(c_int) -> SDL_GUID;
    SDL_JoystickGetDeviceVendor: fn(c_int) -> u16;
    SDL_JoystickGetDeviceProduct: fn(c_int) -> u16;
    SDL_GameControllerNameForIndex: fn(c_int) -> *const c_char;
    SDL_GameControllerOpen: fn(c_int) -> *mut SDL_Gamepad;
    SDL_GameControllerClose: fn(*mut SDL_Gamepad);
}

/// The library names SDL2 goes by, most specific first.
const NAMES: &[&str] = if cfg!(target_os = "windows") {
    &["SDL2.dll"]
} else if cfg!(target_os = "macos") {
    &["libSDL2-2.0.0.dylib", "libSDL2.dylib"]
} else {
    &["libSDL2-2.0.so.0", "libSDL2.so"]
};

/// SDL2, opened on first use; why it couldn't be, as an error string `SDL_GetError` hands out.
fn api() -> Result<&'static Api, &'static CString> {
    static API: OnceLock<Result<Api, CString>> = OnceLock::new();
    API.get_or_init(|| {
        let mut why = Vec::new();
        for name in NAMES {
            // SAFETY: SDL2's initialisers have no requirements; the library stays loaded for the process's life
            match unsafe { libloading::Library::new(name) } {
                // SAFETY: a library under SDL2's name is SDL2
                Ok(lib) => return unsafe { Api::load(lib) }.map_err(|e| CString::new(format!("{name}: {e}")).unwrap_or_default()),
                Err(e) => why.push(format!("{e}")),
            }
        }
        Err(CString::new(format!("no system SDL2 ({})", why.join("; "))).unwrap_or_default())
    })
    .as_ref()
}

/// The device index of the pad with instance id `id` now, if it's still plugged in.
fn index(api: &Api, id: SDL_JoystickID) -> Option<c_int> {
    // SAFETY: SDL is up (a pad was announced)
    unsafe { (0..(api.SDL_NumJoysticks)()).find(|&i| (api.SDL_JoystickGetDeviceInstanceID)(i) == id.0 as i32) }
}

/// SAFETY: `k` and `v` are NUL-terminated strings (SDL copies them).
pub unsafe fn SDL_SetHint(k: *const c_char, v: *const c_char) -> bool {
    api().is_ok_and(|api| unsafe { (api.SDL_SetHint)(k, v) } != 0)
}

/// SAFETY: called on the main thread.
pub unsafe fn SDL_Init(flags: u32) -> bool {
    let Ok(api) = api() else { return false };
    // buttons by position on every pad, as SDL3 has them (SDL2 swaps Nintendo pads' to their labels by default)
    unsafe {
        (api.SDL_SetHint)(SDL_HINT_GAMECONTROLLER_USE_BUTTON_LABELS, c"0".as_ptr());
        (api.SDL_Init)(flags) == 0
    }
}

/// SDL's last error, or why SDL2 couldn't be opened.
pub fn SDL_GetError() -> *const c_char {
    match api() {
        // SAFETY: SDL2's error string, valid until the next SDL call
        Ok(api) => unsafe { (api.SDL_GetError)() },
        Err(why) => why.as_ptr(),
    }
}

/// SDL3's number for a version: major × 1000000 + minor × 1000 + patch.
pub fn SDL_GetVersion() -> i32 {
    let Ok(api) = api() else { return 0 };
    let mut v = SdlVersion { major: 0, minor: 0, patch: 0 };
    // SAFETY: SDL fills the struct
    unsafe { (api.SDL_GetVersion)(&mut v) };
    v.major as i32 * 1_000_000 + v.minor as i32 * 1000 + v.patch as i32
}

/// SDL2's pending game-controller events as the pad code's events (pumping it first: hot-plug, reads).
pub fn poll() -> Vec<Event> {
    let mut out = Vec::new();
    let Ok(api) = api() else { return out };
    // SAFETY: SDL_Event is plain data; SDL_PollEvent fills it, and its `type` says which union member is valid
    unsafe {
        let mut e: SdlEvent = std::mem::zeroed();
        while (api.SDL_PollEvent)(&mut e) != 0 {
            match e.r#type {
                SDL_CONTROLLERDEVICEADDED => {
                    let id = (api.SDL_JoystickGetDeviceInstanceID)(e.cdevice.which);
                    if id >= 0 {
                        out.push(Event::Added { id: id as u32 });
                    }
                }
                SDL_CONTROLLERDEVICEREMOVED => out.push(Event::Removed { id: e.cdevice.which as u32 }),
                SDL_CONTROLLERBUTTONDOWN | SDL_CONTROLLERBUTTONUP => {
                    if let Some(b) = button(e.cbutton.button) {
                        let value = if e.cbutton.state != 0 { 1.0 } else { 0.0 };
                        out.push(Event::Input { id: e.cbutton.which as u32, input: GamepadInput::Button(b), value });
                    }
                }
                SDL_CONTROLLERAXISMOTION => {
                    if let Some((input, value)) = axis(e.caxis.axis, e.caxis.value) {
                        out.push(Event::Input { id: e.caxis.which as u32, input, value });
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// SAFETY: SDL is up.
pub unsafe fn SDL_OpenGamepad(id: SDL_JoystickID) -> *mut SDL_Gamepad {
    match api().ok().and_then(|api| Some((api, index(api, id)?))) {
        // SAFETY: a device index SDL just listed
        Some((api, i)) => unsafe { (api.SDL_GameControllerOpen)(i) },
        None => std::ptr::null_mut(),
    }
}

/// Runs `f` with SDL2 and the pad's device index; `none` when it's gone.
fn by_index<T>(id: SDL_JoystickID, none: T, f: impl FnOnce(&Api, c_int) -> T) -> T {
    match api().ok().and_then(|api| Some((api, index(api, id)?))) {
        Some((api, i)) => f(api, i),
        None => none,
    }
}

/// SAFETY: SDL is up; the name is SDL's, valid until the pad goes.
pub unsafe fn SDL_GetGamepadNameForID(id: SDL_JoystickID) -> *const c_char {
    // SAFETY: a device index SDL just listed
    by_index(id, std::ptr::null(), |api, i| unsafe { (api.SDL_GameControllerNameForIndex)(i) })
}

/// SAFETY: SDL is up.
pub unsafe fn SDL_GetJoystickGUIDForID(id: SDL_JoystickID) -> SDL_GUID {
    // SAFETY: a device index SDL just listed
    by_index(id, SDL_GUID { data: [0; 16] }, |api, i| unsafe { (api.SDL_JoystickGetDeviceGUID)(i) })
}

/// SAFETY: SDL is up.
pub unsafe fn SDL_GetGamepadVendorForID(id: SDL_JoystickID) -> u16 {
    // SAFETY: a device index SDL just listed
    by_index(id, 0, |api, i| unsafe { (api.SDL_JoystickGetDeviceVendor)(i) })
}

/// SAFETY: SDL is up.
pub unsafe fn SDL_GetGamepadProductForID(id: SDL_JoystickID) -> u16 {
    // SAFETY: a device index SDL just listed
    by_index(id, 0, |api, i| unsafe { (api.SDL_JoystickGetDeviceProduct)(i) })
}

/// SAFETY: `pad` came from `SDL_OpenGamepad`, closed once.
pub unsafe fn SDL_CloseGamepad(pad: *mut SDL_Gamepad) {
    if let Ok(api) = api() {
        unsafe { (api.SDL_GameControllerClose)(pad) }
    }
}

/// SAFETY: `pad` is an open pad.
pub unsafe fn SDL_RumbleGamepad(pad: *mut SDL_Gamepad, strong: u16, weak: u16, ms: u32) -> bool {
    api().ok().and_then(|api| api.rumble).is_some_and(|rumble| unsafe { rumble(pad, strong, weak, ms) } == 0)
}

/// SDL2's joystick count (the live check's line).
#[cfg(test)]
pub fn joysticks() -> i32 {
    // SAFETY: SDL is up (the live check started it)
    api().map_or(0, |api| unsafe { (api.SDL_NumJoysticks)() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The event layouts SDL2 writes: a 56-byte event, the button/axis fields where SDL_events.h puts them.
    #[test]
    fn sdl2_event_layout() {
        assert_eq!(std::mem::size_of::<SdlEvent>(), 56);
        assert_eq!(std::mem::offset_of!(ButtonEvent, button), 12);
        assert_eq!(std::mem::offset_of!(ButtonEvent, state), 13);
        assert_eq!(std::mem::offset_of!(AxisEvent, axis), 12);
        assert_eq!(std::mem::offset_of!(AxisEvent, value), 16);
        assert_eq!(std::mem::size_of::<AxisEvent>(), 20);
    }
}
