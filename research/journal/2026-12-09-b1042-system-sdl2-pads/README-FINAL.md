# B1042: pads through the system's SDL2 (system-sdl2 feature)

Task: Read pads through the system's SDL2 behind a `system-sdl2` Cargo feature, SDL3 stays the default (PortMaster sdl2-pads; R23 journal, patch 11).

## Context

The R23 review (`research/journal/2026-12-09-r23-portmaster-patches/README-FINAL.md`, section 11) found that MonkeyX's PortMaster `sdl2-pads.patch` replaced `sdl_pad.rs`'s static SDL3 with hand-written SDL2 FFI linked via `#[link(name="SDL2")]`, and dropped `sdl3-sys` from Cargo.lock. Verdict: rework it as a Cargo feature, with SDL3 as the default.

Reproduced before the change: on main, `cargo check -p hst-base --features system-sdl2` fails with "the package 'hst-base' does not contain this feature: system-sdl2" (`context/b1042/before.txt`).

## What landed

- `hst-base` feature `system-sdl2 = ["dep:libloading"]`. libloading 0.8 is already in the lock via wgpu; it is an optional, desktop-only target dependency.
- New `crates/hst-base/src/sdl_pad/sdl2.rs`: the SDL calls that `sdl_pad.rs` makes, under SDL3's names and types, implemented with SDL2's game-controller API.
- `sdl_pad.rs` switches its `use ... as sdl` by the feature. Only `poll()` and the live check's HID listing differ, so the pad logic, seats, drop-out reconnects, rumble mixing and tests stay one copy for both builds.

## Decisions

1. SDL2 is opened at run time (dlopen of `libSDL2-2.0.so.0` / `libSDL2.so`; `SDL2.dll` and `libSDL2-2.0.0.dylib` elsewhere), not linked. `sdl3-sys` cannot be switched off from hst-base alone: hst and hst-play depend on hst-base with default features, and Cargo has no negative features. So the static SDL3 is still built in this build. SDL2 and SDL3 export the same function names (SDL_Init, SDL_PollEvent, SDL_SetHint, SDL_GetError), so a link-time `-lSDL2` could resolve to SDL3's static copies. dlopen avoids that, needs no SDL2 dev files on the builder, and a device without SDL2 runs without pads and logs a warning.
2. SDL2 announces a pad by device index. The index is turned into its instance id at the event, and the open, name, GUID, vendor and product calls look the index up from the id. The shared code's "Added carries the instance id" therefore holds.
3. `SDL_GAMECONTROLLER_USE_BUTTON_LABELS=0` is set before `SDL_Init`, so Nintendo-style pads stay positional (South = ✕/A), as with SDL3.
4. The hand-kept SDL2 event structs are safe: SDL2's ABI is frozen. The test `sdl2_event_layout` checks the 56-byte event and the field offsets.

## Recipe

PortMaster's build.sh can drop the patch and build with `cargo build -p hst --features hst-base/system-sdl2`.

## Verified

- Default SDL3 build: `tools/check.sh -p hst-base sdl_pad` passed 4 tests.
- `cargo test -p hst-base --features system-sdl2 --lib sdl_pad` passed 5 tests, including the layout test.
- Live check with the feature (`sdl_pad::tests::live`, HST_PADS_SECS=8) on this desktop: the log shows "pads: SDL 2.32.74 gamepads" and "connected "HST vpad 2" 1209:5002". `tools/vpad.py` pressed cross, circle and start, which were read as South, East and Start (`context/b1042/after-vpad.txt`). The system SDL2 here is sdl2-compat 2.32.74, which is the SDL2 API on top of SDL3.

## Not verified / not 1:1

- Not run on a PortMaster handheld, and not with a firmware's real SDL2 (only sdl2-compat on an Arch desktop).
- Not run with a CFW gamecontrollerdb mapping.
- Rumble through SDL2 not exercised (the live check made no rumble request). An SDL2 older than 2.0.9 has no rumble function: it is looked up on its own, so such an SDL2 still reads pads, just without rumble.
- Not compiled for aarch64, or for macOS or Windows, with the feature.
- The full `hst` binary was not built with the feature. Only hst-base's test binary ran, and it links sdl3-sys too.
- The static SDL3 is still compiled in the system-sdl2 build. Dropping it needs a default `sdl3` feature in hst and hst-play's dependency lines, which is outside this task.

Gameplay and sim are untouched. Replay bit-exactness is unaffected: this is the input backend only, and the default build is unchanged.
