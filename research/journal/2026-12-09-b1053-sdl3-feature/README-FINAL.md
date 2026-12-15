# B1053 — leave the built-in SDL3 out of the system-sdl2 build

## Task

The PortMaster / system-SDL2 build compiled SDL3 from source anyway, through `hst-base`'s `sdl3-sys` dependency.
Keep SDL3 out of that build's dependency tree.

## Change

- `hst-base`: `sdl3-sys` is optional behind a new `sdl3` feature, on by default (`default = ["sdl3"]`).
- `hst` and `hst-play` depend on `hst-base` with `default-features = false`. Each has its own default `sdl3`
  feature that passes it through (`hst`: `sdl3 = ["hst-base/sdl3", "hst-play/sdl3"]`; `hst-play`:
  `sdl3 = ["hst-base/sdl3"]`).
- `sdl_pad.rs` gets a `compile_error!` when neither `sdl3` nor `system-sdl2` is on (desktop only).
- PortMaster build command is now `cargo build -p hst --no-default-features --features hst-base/system-sdl2`
  (was `--features hst-base/system-sdl2`, which still compiled SDL3).

## Checks

- Before (branch base): `cargo tree -p hst --features hst-base/system-sdl2 -e normal -i sdl3-sys` listed
  sdl3-sys v0.7.4 under hst-base, hst and hst-play.
- After: `cargo tree -p hst --no-default-features --features hst-base/system-sdl2 -e normal -i sdl3-sys` prints
  "nothing to print". libloading is still present.
- Desktop default: `cargo tree -p hst -i sdl3-sys` still shows sdl3-sys.
- `cargo check -p hst --no-default-features --features hst-base/system-sdl2` passes.
- `cargo check -p hst` passes.
- `cargo check -p hst-base --no-default-features` stops on the `compile_error!` message, as intended.
- Dev-dependencies (hst-base with `testing`) keep default features, so tests still build SDL3. fuzz/ uses defaults.

## Not verified / not 1:1

- No gameplay change, so nothing to compare against the original.
- The system-sdl2 build was not run on a handheld (no device here). It was only checked to compile and to leave
  sdl3-sys out of the dependency tree.
