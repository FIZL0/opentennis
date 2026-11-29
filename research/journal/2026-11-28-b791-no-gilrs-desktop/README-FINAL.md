# B791 — no gilrs in desktop builds

## What changed

- Since B788, Windows, macOS and Linux read pads through SDL3 (`crates/hst-base/src/sdl_pad.rs`). But bevy's default feature `default_platform` still pulled in `bevy_gilrs`. So gilrs was compiled, and its plugin was only disabled at runtime.
- Root `Cargo.toml` now has `[workspace.dependencies] bevy` with `default-features = false`. It lists bevy 0.20.1's default features minus `bevy_gilrs`. It also adds `gamepad`, which bevy_gilrs used to bring in and which the SDL pads' `Gamepad` input needs.
- `hst`, `hst-base` and `hst-play` use `bevy = { workspace = true, ... }`.
- `crates/hst/Cargo.toml` turns `bevy_gilrs` back on for `cfg(any(ios, android, wasm32))`.
- `main.rs` drops the desktop `disable::<GilrsPlugin>()`, because that type no longer exists there. The wasm quiet-run disable stays.
- The gilrs-core patch in `[patch.crates-io]` stays. It holds the iOS backend, and iOS, Android and web builds still compile gilrs-core. Its comment now says it is built only for those. `tools/patches.py` still checks that `fuzz/Cargo.toml` mirrors the list.

## How it was checked

- `cargo tree -p hst --target <t> -e normal` shows no gilrs for `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` and `aarch64-apple-darwin`.
- The feature sets of every `bevy_*` crate were compared with main for linux, ios, android and wasm32. The only difference is `bevy_gilrs` gone on desktop. Mobile and web are identical.
- Builds that pass:
  - `cargo check -p hst --all-targets` (linux)
  - `--target wasm32-unknown-unknown`
  - Android: `--example hst --features android --target aarch64-linux-android`, with the NDK toolchain as `tools/apk.sh` sets it up
  - iOS: `tools/ios-build.sh check -p hst`

## Not verified / not 1:1

- No gameplay or render change, so there is nothing to match against the original.
- Windows and macOS were checked through `cargo tree` feature resolution only. They were not built, because their SDL3 cross builds are slow.
- Pads were not tried live. This is a build-only change, and the SDL path is unchanged since B788.
