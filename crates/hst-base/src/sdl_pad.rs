//! B788: controllers on the desktops (Windows, macOS, Linux) through SDL3's gamepad API, in place of gilrs. SDL knows
//! far more pads (its mapping database), reads Valve, Xbox, PlayStation and Switch controllers directly over HID (the
//! 2026 Steam Controller too, with Steam closed), and follows Steam's rules by itself: started from Steam, it skips the
//! physical pads Steam lists in `SDL_GAMECONTROLLER_IGNORE_DEVICES` and reads Steam's virtual pads (named and typed
//! after the pads they stand in for); otherwise it skips Steam's virtual pads, which only mirror pads it already reads.
//! So every physical controller is one pad, and one seat, either way.
//!
//! This turns SDL's gamepad events into the raw gamepad messages gilrs wrote (as `android_pad.rs` does on Android):
//! menus, seats and matches read pads through Bevy's `Gamepad` as before, with the same bindings. Buttons are by
//! position (South = ✕/A, …), the sticks' Y axes point up, the analog triggers are L2/R2 from 0 to 1. A pad that comes
//! back after a drop-out (a Bluetooth blip) keeps its entity, as gilrs kept its id: the first gone pad of the same kind.
//! Rumble requests drive SDL's rumble; requests that overlap add up, as with gilrs.
//!
//! SDL is called only from the main thread (`NonSendMut`): macOS wants that.
//!
//! B1042: the `system-sdl2` Cargo feature reads the pads through the system's SDL2 instead (`sdl_pad/sdl2.rs`), for
//! handheld firmwares whose controller mappings are written for it (PortMaster). The default stays the built-in SDL3.

use std::collections::HashMap;
use std::ffi::CStr;
use std::time::{Duration, Instant};

use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, GamepadInput, GamepadRumbleIntensity, GamepadRumbleRequest};
use bevy::prelude::*;
#[cfg(feature = "system-sdl2")]
use sdl2 as sdl;
#[cfg(not(feature = "system-sdl2"))]
use sdl3_sys::everything as sdl;
// B1053: the built-in SDL3 is a default feature; a desktop build with it off needs the system's SDL2 instead
#[cfg(not(any(feature = "sdl3", feature = "system-sdl2")))]
compile_error!("desktop pads need an SDL: keep the default `sdl3` feature or turn on `hst-base/system-sdl2`");

#[cfg(feature = "system-sdl2")]
mod sdl2;
#[cfg(feature = "system-sdl2")]
use sdl2::poll;

/// The pad button for an SDL gamepad button.
fn button(b: u8) -> Option<GamepadButton> {
    use GamepadButton::*;
    let b = sdl::SDL_GamepadButton(b as i32);
    Some(match b {
        sdl::SDL_GAMEPAD_BUTTON_SOUTH => South,
        sdl::SDL_GAMEPAD_BUTTON_EAST => East,
        sdl::SDL_GAMEPAD_BUTTON_WEST => West,
        sdl::SDL_GAMEPAD_BUTTON_NORTH => North,
        sdl::SDL_GAMEPAD_BUTTON_BACK => Select,
        sdl::SDL_GAMEPAD_BUTTON_GUIDE => Mode,
        sdl::SDL_GAMEPAD_BUTTON_START => Start,
        sdl::SDL_GAMEPAD_BUTTON_LEFT_STICK => LeftThumb,
        sdl::SDL_GAMEPAD_BUTTON_RIGHT_STICK => RightThumb,
        sdl::SDL_GAMEPAD_BUTTON_LEFT_SHOULDER => LeftTrigger,
        sdl::SDL_GAMEPAD_BUTTON_RIGHT_SHOULDER => RightTrigger,
        sdl::SDL_GAMEPAD_BUTTON_DPAD_UP => DPadUp,
        sdl::SDL_GAMEPAD_BUTTON_DPAD_DOWN => DPadDown,
        sdl::SDL_GAMEPAD_BUTTON_DPAD_LEFT => DPadLeft,
        sdl::SDL_GAMEPAD_BUTTON_DPAD_RIGHT => DPadRight,
        // the extras (share/capture, back paddles, touchpad click) bind nothing but are still a pad's own presses
        _ if b.0 >= sdl::SDL_GAMEPAD_BUTTON_MISC1.0 && b.0 < sdl::SDL_GAMEPAD_BUTTON_COUNT.0 => Other(b.0 as u32),
        _ => return None,
    })
}

/// The pad input and its value for an SDL axis at `v` (-32768..32767; the triggers 0..32767).
fn axis(a: u8, v: i16) -> Option<(GamepadInput, f32)> {
    use GamepadAxis::*;
    let unit = (v as f32 / 32767.0).clamp(-1.0, 1.0);
    let a = sdl::SDL_GamepadAxis(a as i32);
    Some(match a {
        sdl::SDL_GAMEPAD_AXIS_LEFTX => (GamepadInput::Axis(LeftStickX), unit),
        sdl::SDL_GAMEPAD_AXIS_LEFTY => (GamepadInput::Axis(LeftStickY), -unit),
        sdl::SDL_GAMEPAD_AXIS_RIGHTX => (GamepadInput::Axis(RightStickX), unit),
        sdl::SDL_GAMEPAD_AXIS_RIGHTY => (GamepadInput::Axis(RightStickY), -unit),
        sdl::SDL_GAMEPAD_AXIS_LEFT_TRIGGER => (GamepadInput::Button(GamepadButton::LeftTrigger2), unit.max(0.0)),
        sdl::SDL_GAMEPAD_AXIS_RIGHT_TRIGGER => (GamepadInput::Button(GamepadButton::RightTrigger2), unit.max(0.0)),
        _ => return None,
    })
}

/// One rumble request still playing.
#[derive(Clone, Copy, Debug)]
struct Buzz {
    until: Instant,
    strong: f32,
    weak: f32,
}

/// What the motors play now: the playing requests added up (each motor at most full), as SDL's 0..65535, and for how
/// long the longest of them still runs. Nothing playing is (0, 0).
fn mix(buzzes: &[Buzz], now: Instant) -> (u16, u16, Duration) {
    let on: Vec<&Buzz> = buzzes.iter().filter(|b| b.until > now).collect();
    let sum = |f: fn(&Buzz) -> f32| (on.iter().map(|b| f(b)).sum::<f32>().clamp(0.0, 1.0) * 65535.0) as u16;
    let left = on.iter().map(|b| b.until - now).max().unwrap_or_default();
    (sum(|b| b.strong), sum(|b| b.weak), left)
}

/// One open SDL gamepad.
struct Pad {
    entity: Entity,
    handle: *mut sdl::SDL_Gamepad,
    /// SDL's GUID: the kind of pad, which a pad coming back is matched by.
    kind: [u8; 16],
    buzzes: Vec<Buzz>,
    /// The motors' last setting sent to SDL.
    /// What SDL was last told to play, and when its timer for it runs out.
    playing: (u16, u16, Instant),
}

/// SDL's state: the open pads by SDL instance id, and the entities of pads that went away (with their kind), which a
/// pad of that kind coming back takes again.
#[derive(Default)]
struct Sdl {
    pads: HashMap<u32, Pad>,
    gone: Vec<(Entity, [u8; 16])>,
}

/// Starts SDL's gamepad subsystem (on the main thread, in the app's build) and reads its pads before the input
/// systems each frame. No SDL (it failed to start): no pads, and a warning in the log.
pub fn plugin(app: &mut App) {
    let set = |k: *const std::ffi::c_char, v: &CStr| {
        // SAFETY: both are NUL-terminated strings SDL copies
        unsafe { sdl::SDL_SetHint(k, v.as_ptr()) };
    };
    // the window is winit's, not SDL's: pads are read whatever has focus (as with gilrs), and Ctrl+C stays the app's
    set(sdl::SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS, c"1");
    set(sdl::SDL_HINT_NO_SIGNAL_HANDLERS, c"1");
    set(sdl::SDL_HINT_APP_NAME, c"OpenTennis");
    // SAFETY: called once, on the main thread
    if !unsafe { sdl::SDL_Init(sdl::SDL_INIT_GAMEPAD) } {
        warn!("pads: SDL didn't start ({}): no controllers", error());
        return;
    }
    info!(
        "pads: SDL {} gamepads (SDL_GAMECONTROLLER_IGNORE_DEVICES={} SDL_GAMECONTROLLER_ALLOW_STEAM_VIRTUAL_GAMEPAD={})",
        version(),
        std::env::var("SDL_GAMECONTROLLER_IGNORE_DEVICES").unwrap_or_else(|_| "-".into()),
        std::env::var("SDL_GAMECONTROLLER_ALLOW_STEAM_VIRTUAL_GAMEPAD").unwrap_or_else(|_| "-".into()),
    );
    app.insert_non_send(Sdl::default())
        .add_systems(PreUpdate, read.before(bevy::input::InputSystems))
        .add_systems(PostUpdate, rumble);
}

/// SDL's last error.
fn error() -> String {
    // SAFETY: SDL_GetError returns a NUL-terminated string (empty when there is none)
    unsafe { CStr::from_ptr(sdl::SDL_GetError()) }.to_string_lossy().into_owned()
}

fn version() -> String {
    let v = sdl::SDL_GetVersion();
    format!("{}.{}.{}", v / 1_000_000, v / 1000 % 1000, v % 1000)
}

#[derive(bevy::ecs::system::SystemParam)]
struct Out<'w> {
    raw: MessageWriter<'w, bevy::input::gamepad::RawGamepadEvent>,
    connections: MessageWriter<'w, GamepadConnectionEvent>,
    buttons: MessageWriter<'w, bevy::input::gamepad::RawGamepadButtonChangedEvent>,
    axes: MessageWriter<'w, bevy::input::gamepad::RawGamepadAxisChangedEvent>,
}

impl Out<'_> {
    fn connection(&mut self, event: GamepadConnectionEvent) {
        self.raw.write(event.clone().into());
        self.connections.write(event);
    }

    fn input(&mut self, gamepad: Entity, input: GamepadInput, value: f32) {
        use bevy::input::gamepad::{RawGamepadAxisChangedEvent as A, RawGamepadButtonChangedEvent as B};
        match input {
            GamepadInput::Button(b) => {
                self.raw.write(B::new(gamepad, b, value).into());
                self.buttons.write(B::new(gamepad, b, value));
            }
            GamepadInput::Axis(a) => {
                self.raw.write(A::new(gamepad, a, value).into());
                self.axes.write(A::new(gamepad, a, value));
            }
        }
    }
}

/// What a pad turned into for the app, kept apart from SDL so the tests can feed it.
enum Event {
    Added { id: u32 },
    Removed { id: u32 },
    Input { id: u32, input: GamepadInput, value: f32 },
}

/// SDL's pending gamepad events (pumping it first: hot-plug, HID reads).
#[cfg(not(feature = "system-sdl2"))]
fn poll() -> Vec<Event> {
    let mut out = Vec::new();
    // SAFETY: SDL_Event is plain data; SDL_PollEvent fills it, and its `type` says which union member is valid
    unsafe {
        let mut e: sdl::SDL_Event = std::mem::zeroed();
        while sdl::SDL_PollEvent(&mut e) {
            let t = sdl::SDL_EventType(e.r#type);
            match t {
                sdl::SDL_EVENT_GAMEPAD_ADDED => out.push(Event::Added { id: e.gdevice.which.0 }),
                sdl::SDL_EVENT_GAMEPAD_REMOVED => out.push(Event::Removed { id: e.gdevice.which.0 }),
                sdl::SDL_EVENT_GAMEPAD_BUTTON_DOWN | sdl::SDL_EVENT_GAMEPAD_BUTTON_UP => {
                    if let Some(b) = button(e.gbutton.button) {
                        let value = if e.gbutton.down { 1.0 } else { 0.0 };
                        out.push(Event::Input { id: e.gbutton.which.0, input: GamepadInput::Button(b), value });
                    }
                }
                sdl::SDL_EVENT_GAMEPAD_AXIS_MOTION => {
                    if let Some((input, value)) = axis(e.gaxis.axis, e.gaxis.value) {
                        out.push(Event::Input { id: e.gaxis.which.0, input, value });
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// An added pad, opened (a null handle: it couldn't be).
struct Opened {
    handle: *mut sdl::SDL_Gamepad,
    name: String,
    vendor: u16,
    product: u16,
    kind: [u8; 16],
}

/// Opens an added pad: its handle, name, USB ids and kind.
fn open(id: u32) -> Opened {
    let id = sdl::SDL_JoystickID(id);
    // SAFETY: SDL owns the returned strings; a null name is left as a default
    unsafe {
        let handle = sdl::SDL_OpenGamepad(id);
        let name = sdl::SDL_GetGamepadNameForID(id);
        let name = if name.is_null() { format!("Controller {}", id.0) } else { CStr::from_ptr(name).to_string_lossy().into_owned() };
        let kind = sdl::SDL_GetJoystickGUIDForID(id).data;
        Opened { handle, name, vendor: sdl::SDL_GetGamepadVendorForID(id), product: sdl::SDL_GetGamepadProductForID(id), kind }
    }
}

fn read(mut commands: Commands, mut state: NonSendMut<Sdl>, mut out: Out) {
    apply(poll(), open, &mut commands, &mut state, &mut out);
}

/// The app's side of SDL's events: a pad added connects a `Gamepad` (a gone one of its kind again, or a new entity), its
/// inputs go to that entity, a pad removed disconnects it. `open` opens an added pad (SDL's, or the tests').
fn apply(events: Vec<Event>, open: impl Fn(u32) -> Opened, commands: &mut Commands, state: &mut Sdl, out: &mut Out) {
    for event in events {
        match event {
            Event::Added { id } => {
                if state.pads.contains_key(&id) {
                    continue;
                }
                let Opened { handle, name, vendor, product, kind } = open(id);
                if handle.is_null() {
                    warn!("pads: couldn't open {name:?}: {}", error());
                    continue;
                }
                let entity = match state.gone.iter().position(|(_, k)| *k == kind) {
                    Some(i) => state.gone.remove(i).0,
                    None => commands.spawn_empty().id(),
                };
                info!("pads: connected {name:?} {vendor:04x}:{product:04x} as {entity}");
                let connection = GamepadConnection::Connected { name, vendor_id: Some(vendor).filter(|&v| v != 0), product_id: Some(product).filter(|&p| p != 0) };
                out.connection(GamepadConnectionEvent::new(entity, connection));
                state.pads.insert(id, Pad { entity, handle, kind, buzzes: Vec::new(), playing: (0, 0, Instant::now()) });
            }
            Event::Removed { id } => {
                let Some(pad) = state.pads.remove(&id) else { continue };
                info!("pads: disconnected {}", pad.entity);
                if !TESTING {
                    // SAFETY: opened by `open`, closed once
                    unsafe { sdl::SDL_CloseGamepad(pad.handle) };
                }
                out.connection(GamepadConnectionEvent::new(pad.entity, GamepadConnection::Disconnected));
                state.gone.push((pad.entity, pad.kind));
            }
            Event::Input { id, input, value } => {
                if let Some(pad) = state.pads.get(&id) {
                    out.input(pad.entity, input, value);
                }
            }
        }
    }
}

/// The tests' pads have made-up handles, never handed to SDL.
const TESTING: bool = cfg!(test);

/// Plays the rumble requests on SDL's pads: each `Add` runs for its duration beside the others, `Stop` ends them all.
fn rumble(mut requests: MessageReader<GamepadRumbleRequest>, mut state: NonSendMut<Sdl>) {
    let now = Instant::now();
    for r in requests.read() {
        let Some(pad) = state.pads.values_mut().find(|p| p.entity == r.gamepad()) else { continue };
        match *r {
            GamepadRumbleRequest::Add { duration, intensity: GamepadRumbleIntensity { strong_motor, weak_motor }, .. } => {
                pad.buzzes.push(Buzz { until: now + duration, strong: strong_motor, weak: weak_motor })
            }
            GamepadRumbleRequest::Stop { .. } => pad.buzzes.clear(),
        }
    }
    for pad in state.pads.values_mut() {
        pad.buzzes.retain(|b| b.until > now);
        let (strong, weak, left) = mix(&pad.buzzes, now);
        // resent when the mix changes or a new request runs past SDL's timer (it stops the motors when that runs out)
        if (strong, weak) != (pad.playing.0, pad.playing.1) || now + left > pad.playing.2 {
            pad.playing = (strong, weak, now + left);
            // SAFETY: an open pad's handle
            unsafe { sdl::SDL_RumbleGamepad(pad.handle, strong, weak, left.as_millis().min(u32::MAX as u128) as u32) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_by_position() {
        assert_eq!(button(sdl::SDL_GAMEPAD_BUTTON_SOUTH.0 as u8), Some(GamepadButton::South));
        assert_eq!(button(sdl::SDL_GAMEPAD_BUTTON_EAST.0 as u8), Some(GamepadButton::East));
        assert_eq!(button(sdl::SDL_GAMEPAD_BUTTON_BACK.0 as u8), Some(GamepadButton::Select));
        assert_eq!(button(sdl::SDL_GAMEPAD_BUTTON_LEFT_SHOULDER.0 as u8), Some(GamepadButton::LeftTrigger));
        assert_eq!(button(sdl::SDL_GAMEPAD_BUTTON_DPAD_RIGHT.0 as u8), Some(GamepadButton::DPadRight));
        assert!(matches!(button(sdl::SDL_GAMEPAD_BUTTON_LEFT_PADDLE1.0 as u8), Some(GamepadButton::Other(_))));
        assert_eq!(button(sdl::SDL_GAMEPAD_BUTTON_COUNT.0 as u8), None);
    }

    /// Sticks up are positive (SDL's Y points down), full deflection is ±1, triggers are L2/R2 from 0 to 1.
    #[test]
    fn axes_as_gilrs_had_them() {
        let ly = sdl::SDL_GAMEPAD_AXIS_LEFTY.0 as u8;
        assert_eq!(axis(ly, -32768), Some((GamepadInput::Axis(GamepadAxis::LeftStickY), 1.0)));
        assert_eq!(axis(ly, 32767), Some((GamepadInput::Axis(GamepadAxis::LeftStickY), -1.0)));
        assert_eq!(axis(sdl::SDL_GAMEPAD_AXIS_RIGHTX.0 as u8, 32767), Some((GamepadInput::Axis(GamepadAxis::RightStickX), 1.0)));
        let rt = sdl::SDL_GAMEPAD_AXIS_RIGHT_TRIGGER.0 as u8;
        assert_eq!(axis(rt, 32767), Some((GamepadInput::Button(GamepadButton::RightTrigger2), 1.0)));
        assert_eq!(axis(rt, 0), Some((GamepadInput::Button(GamepadButton::RightTrigger2), 0.0)));
        assert_eq!(axis(99, 5), None);
    }

    #[test]
    fn rumbles_add_up_and_run_out() {
        let now = Instant::now();
        let ms = Duration::from_millis;
        let buzzes = [Buzz { until: now + ms(100), strong: 0.6, weak: 0.2 }, Buzz { until: now + ms(300), strong: 0.6, weak: 0.0 }];
        assert_eq!(mix(&buzzes, now), (65535, 13107, ms(300)));
        assert_eq!(mix(&buzzes, now + ms(150)), (39321, 0, ms(150)));
        assert_eq!(mix(&buzzes, now + ms(300)), (0, 0, Duration::ZERO));
    }

    /// Scripted SDL events for `feed`, one frame's worth per update.
    #[derive(Resource, Default)]
    struct Script(Vec<Vec<Event>>);

    fn feed(mut commands: Commands, mut script: ResMut<Script>, mut state: NonSendMut<Sdl>, mut out: Out) {
        let events = if script.0.is_empty() { Vec::new() } else { script.0.remove(0) };
        // pads 1 and 2 are GuliKits (one kind), 3 a Steam Controller
        let open = |id: u32| Opened {
            handle: std::ptr::NonNull::dangling().as_ptr(),
            name: if id == 3 { "Steam Controller".into() } else { "GuliKit Controller".into() },
            vendor: if id == 3 { 0x28de } else { 0x0079 },
            product: if id == 3 { 0x1304 } else { 0x181c },
            kind: [if id == 3 { 3 } else { 1 }; 16],
        };
        apply(events, open, &mut commands, &mut state, &mut out);
    }

    fn pads(app: &mut App) -> Vec<(Entity, String)> {
        let mut q = app.world_mut().query::<(Entity, &Gamepad, &Name)>();
        let mut v: Vec<_> = q.iter(app.world()).map(|(e, _, n)| (e, n.to_string())).collect();
        v.sort();
        v
    }

    /// B788: one `Gamepad` per SDL pad (each physical controller one seat), its presses on its own entity, and a pad
    /// that drops out and comes back keeps its entity (and so its seat).
    #[test]
    fn one_gamepad_per_pad() {
        use Event::*;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin)).init_resource::<Script>().insert_non_send(Sdl::default());
        app.add_systems(PreUpdate, feed.before(bevy::input::InputSystems));
        let press = |id, b| Input { id, input: GamepadInput::Button(b), value: 1.0 };
        app.world_mut().resource_mut::<Script>().0 = vec![
            vec![Added { id: 1 }, Added { id: 2 }, Added { id: 3 }],
            vec![press(3, GamepadButton::South)],
            vec![Removed { id: 1 }],
            vec![Added { id: 4 }],
        ];
        app.update();
        let first = pads(&mut app);
        let mut names: Vec<&str> = first.iter().map(|(_, n)| n.as_str()).collect();
        names.sort();
        assert_eq!(names, ["GuliKit Controller", "GuliKit Controller", "Steam Controller"]);
        app.update();
        let steam = first.iter().find(|(_, n)| n == "Steam Controller").unwrap().0;
        assert!(app.world().get::<Gamepad>(steam).unwrap().just_pressed(GamepadButton::South));
        assert!(first.iter().filter(|(e, _)| *e != steam).all(|(e, _)| !app.world().get::<Gamepad>(*e).unwrap().pressed(GamepadButton::South)));
        app.update();
        assert_eq!(pads(&mut app).len(), 2);
        // the GuliKit back as SDL pad 4: the same entity as before
        app.update();
        assert_eq!(pads(&mut app), first);
    }

    /// The pads SDL gives this machine, for a few seconds (`HST_PADS_SECS`, default 3) with their presses: a live check
    /// without a window. `cargo test -p hst-base sdl_pad::tests::live -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::log::LogPlugin::default(), bevy::input::InputPlugin, plugin));
        let secs: u64 = std::env::var("HST_PADS_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            app.update();
            let mut q = app.world_mut().query::<(Entity, &Gamepad, &Name)>();
            for (e, g, n) in q.iter(app.world()) {
                for b in g.get_just_pressed() {
                    println!("{e} {n}: {b:?}");
                }
            }
            std::thread::sleep(Duration::from_millis(16));
        }
        #[cfg(feature = "system-sdl2")]
        println!("SDL joysticks: {}", sdl::joysticks());
        // SAFETY: SDL is up (the plugin started it); the lists are SDL's to free
        #[cfg(not(feature = "system-sdl2"))]
        unsafe {
            let mut n = 0;
            let sticks = sdl::SDL_GetJoysticks(&mut n);
            println!("SDL joysticks: {n}");
            sdl::SDL_free(sticks.cast());
            let mut d = sdl::SDL_hid_enumerate(0x28de, 0);
            let head = d;
            while !d.is_null() {
                let path = CStr::from_ptr((*d).path).to_string_lossy();
                println!("Valve HID {:04x}:{:04x} {path} usage {:x}:{:x} if {}", (*d).vendor_id, (*d).product_id, (*d).usage_page, (*d).usage, (*d).interface_number);
                d = (*d).next;
            }
            sdl::SDL_hid_free_enumeration(head);
        }
        let mut q = app.world_mut().query::<(Entity, &Gamepad, &Name)>();
        for (e, g, n) in q.iter(app.world()) {
            println!("pad {e}: {n} {:04x}:{:04x}", g.vendor_id().unwrap_or(0), g.product_id().unwrap_or(0));
        }
    }
}
