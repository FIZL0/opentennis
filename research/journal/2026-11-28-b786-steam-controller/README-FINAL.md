# B786 Steam Controller (2026, puck 28de:1304) read as a controller.

## Problem

Outside Steam Input, `seats::readable` skipped every Steam virtual pad 28de:11ff ("Microsoft X-Box 360 pad N").
For the Steam Controller that virtual pad is its only gamepad. On this machine the puck shows as 8 HID interfaces
`0003:28DE:1304.*` in `/sys/bus/hid/devices`, and its input nodes (event3-6) are keyboard/mouse only.

The user also reported that it fails when launched from Steam as a non-Steam game, with Steam Input on or off.

## Check of gilrs-core 0.6.8 (source read)

- It enumerates udev input devices with `ID_INPUT_JOYSTICK=1`. The inotify fallback is used only in flatpak or with `GILRS_DISABLE_UDEV`.
- It opens any device with at least 1 button and at least 2 axes.
- No vendor filter, and no limit on event numbers (event274+ is fine).
- `/dev/input/event*` are `root:input 0660` and the user is in group `input`.

So gilrs should open Steam's virtual pad nodes. The drop was in our code.

## Fix

- New module `crates/hst-base/src/seats/steam_pads.rs`, registered as a plugin in `crates/hst/src/main.rs`.
- Each frame (PreUpdate, after the input systems) it classifies every virtual pad:
  - If no other pad is connected, it is the controller's own.
  - Otherwise its first press is compared to the other pads' presses up to 3 frames before or after (not buttons merely held, so a
    Steam Controller press of a button a GuliKit holds isn't a mirror). A match means Mirror (not read); no match
    means Own (read). A Mirror left as the only pad becomes Own.
- A virtual pad is read only when it is Own and either:
  - a Valve controller (HID 28de, product 0x1100-0x13ff, not 11ff) is connected with no gamepad of its own, or
  - no non-virtual pad is connected.
- `seats::pick`: without Steam's ignore list, or when Steam's list names 28de:11ff itself, the virtual pad goes through the
  classifier. When the list exists and does not name it, the pick is unchanged (read).
- `readable` identifies the pad by its Gamepad component's address, refreshed every frame, because its signature only gets `&Gamepad`.
- Startup log line: `pads: SDL_GAMECONTROLLER_IGNORE_DEVICES=… SDL_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT=… SteamAppId=… SteamGameId=… SteamEnv=…`.
- Also logged: `pads: connected <name> vid:pid` / `disconnected`, and when a virtual pad turns out to be a controller of its own.
  These go to the desktop log file.

## Tests

- `seats::tests::steam_virtual_pad_pick`
- `steam_pads::tests`: alone pad, mirror vs Steam Controller, mirror ahead of its pad, valve_unmatched

## Not verified / not 1:1

- Live check with the puck and GuliKits, one seat per physical pad: not done. The run was unattended, no GuliKits were plugged in,
  and the Steam Controller was off (no 28de:11ff pad existed during the session). The classifier is only unit-tested.
- What Steam actually puts in `SDL_GAMECONTROLLER_IGNORE_DEVICES` for a non-Steam game (Steam Input on or off) was not captured.
  The new startup log line records it on the next launch from Steam. The pick handles both cases (list naming 11ff or not).
- A Steam virtual pad that is never pressed is not read (not listed among controllers) until its first press.
- The first press of the Steam Controller beside other pads only classifies it (takes about 4 frames) and is not acted on.
- Valve controller product range 0x1100-0x13ff comes from known ids (1102, 1142, 1205, 1304). The 2026 controller's wired and
  Bluetooth ids were not seen.
- Not 1:1: this is not gameplay, and no original-game behaviour is involved.
- `readable` finds a virtual pad by its `Gamepad` component's address, refreshed each frame in PreUpdate: if
  something moves a gamepad entity to another archetype later in the same frame, that pad reads wrong for one frame.
  Changing `readable`'s signature would touch every caller (spec review).
- A mirror whose real pad's press lands more than 3 frames after it would be taken for a controller of its own;
  a Mirror is never rechecked while its real pad stays.
- `SDL_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT` is logged, not applied (Steam isn't known to set it).
