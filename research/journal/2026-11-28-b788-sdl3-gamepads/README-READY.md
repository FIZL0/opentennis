# B788: desktop controllers through SDL3

## What changed

- Windows, macOS and Linux read controllers through SDL3's gamepad API (`crates/hst-base/src/sdl_pad.rs`) instead of gilrs. iOS, Android and the browser keep their own input.
- SDL3 comes from the `sdl3-sys` crate. It is built from source and linked in statically. Audio, video, render, gpu, camera, dialog and tray are left out. `sdl-unix-console-build` is on, so Linux needs no X11 or Wayland headers. No player build ships an SDL library.
- The backend writes the same Bevy raw gamepad events that bevy_gilrs wrote (connection, button, axis). So seats, handedness, vpads, netplay and replays are unchanged.
- Stick Y is flipped to Bevy's up-positive. Triggers are 0..1 button values. Extra buttons become `Other(n)`.
- SDL runs only on the main thread, as a non-send resource. macOS needs this.
- A pad that reconnects gets its old entity back when its SDL GUID matches, as gilrs did.
- Rumble requests add up per motor, capped at full. SDL is told only when the mix changes.
- B786's press-matching classifier (`seats/steam_pads.rs`) is gone. So is the 28de:11ff special case in `seats::readable`.
- SDL now hides Steam's virtual pads by itself, unless Steam launched the game. Steam then sets `SDL_GAMECONTROLLER_ALLOW_STEAM_VIRTUAL_GAMEPAD` and `SDL_GAMECONTROLLER_IGNORE_DEVICES`. These hide the physical pads that Steam mirrors.
- SDL also has a HIDAPI driver for the 2026 Steam Controller (28de:1304). It is on by default.
- B787's X11-under-Steam switch stays. It now lives in `seats/steam_window.rs`.
- At startup the game logs `pads: SDL x.y.z gamepads (...)` with the two Steam variables. This helps with bug reports.
- Release builds: `tools/release.sh` refuses any desktop binary that has no SDL3 built in.
- The aarch64 Linux container now installs cmake (`tools/linux-aarch64.sh`). `tools/build.sh` sets an old image up again.
- `tools/macos-build.sh` writes a cmake toolchain file for the cross build. It checks for static libraries, uses the LLVM archiver, and takes libraries only from the SDK.
- `crates/hst/linux/OpenTennis.sh` also sets `SDL_JOYSTICK_DISABLE_UDEV` when there is no udev (muOS).

## How it was checked

- Unit tests in `sdl_pad` (`tools/check.sh -p hst-base sdl_pad`, 4 pass). They cover:
  - button and axis mapping
  - rumble mixing
  - a seat test: two GuliKits and a Steam Controller give three gamepads. A press lands on the right one. Unplugging leaves two. A GuliKit coming back keeps its old entity.
- The `steam_window` test still passes.
- Live, with two uinput pads while Steam ran. One pad was a fake Steam virtual pad (28de:11ff). The other had a GuliKit's id.
  - Outside Steam, only the GuliKit-id pad was read. The fake virtual pad and Steam's own mirror of it were skipped.
  - With Steam's launch variables (`ALLOW_STEAM_VIRTUAL_GAMEPAD=1`, `IGNORE_DEVICES` naming the physical pad), only the virtual pads were read.
  - With `IGNORE_DEVICES=0x28de/0x11ff`, only the GuliKit-id pad was read.
  - In each case, one pad gave one gamepad.
- The ignored `live` test in `sdl_pad` (`HST_PADS_SECS`) prints pads and presses for a hand check.
- Builds:
  - Windows (mingw cross) links with SDL static. It imports only system DLLs.
  - iOS check, Android check (`--features android,ship`) and web check pass.
  - macOS cross build (`tools/macos-build.sh build -p hst`) links with SDL built in; the binary uses only system frameworks (IOKit, GameController, CoreHaptics, ForceFeedback), no SDL dylib.

## Not verified / not 1:1

- Real hardware presses. The Steam Controller was asleep and no GuliKit was plugged in. So one seat per physical pad, launched from Steam and outside it, is proven only with uinput stand-ins. A person with the pads needs to check this.
- A non-Steam pad with Steam fully closed. The uinput run had Steam open in the background.
- Windows and macOS at runtime. They were built, not run.
- The aarch64 container build. The image needs setting up again with cmake.
- PortMaster and muOS handhelds running SDL.
- Pad names now come from SDL's database, not gilrs's. A name shown in the game may differ from before.
- Analog stick dead zones and trigger thresholds are Bevy's, as before. But SDL's raw axis scale (±32767) differs slightly from gilrs's. Not compared side by side.
