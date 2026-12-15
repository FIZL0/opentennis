# B1040 — KMS display for handhelds with no display server (READY)

## Source

MonkeyX's PortMaster `kms-display` patch (R23 journal `research/journal/2026-12-09-r23-portmaster-patches/README-FINAL.md`,
patch 5). The R23 verdict was **rework**: gate on aarch64 Linux, make the fbdev `wanted()` ask the KMS probe, and unit-test
the refusal. This task does that.

## What landed

- `crates/hst-base/src/kms.rs`: the patch's libdrm/libgbm dlopen, GBM surface and page flips, with one flip queued at a
  time (kept as in the patch), except: when a flip doesn't land within ~100 ms, the buffer that was on the screen goes
  back to GBM only after the next mode set has replaced it (the patch released it at once, though it may still be shown).
- A probe in the same module. It looks at `/dev/dri/card0`..`card3` and takes a card only when it has a connected
  connector with a mode and a CRTC, and only when this process is (or can become) the DRM master (`drmSetMaster`
  succeeds: it does for the first opener of a card nobody holds, and fails while a compositor holds it). The result is cached once per
  process (`OnceLock`). Refusals: `NoCard`, `NoLibraries`, `CantOpen`, `RenderOnly`, `NoScreen`, `NoCrtc`, `NotMaster`,
  `NoGbm`.
- `crates/hst-base/src/fbdev.rs`: `wanted()` now returns:
  - `HST_FBDEV=0` → winit;
  - `HST_FBDEV=1` → the plugin;
  - otherwise, the plugin only when there is no `WAYLAND_DISPLAY`, `WAYLAND_SOCKET` or `DISPLAY`, and either `/dev/fb0`
    exists or the KMS probe finds a screen.
  The probe is asked last and only with no `/dev/fb0`, so a machine with a framebuffer (muOS, Knulli) chooses as before
  without opening a card. `fbdev::plugin` too probes only when there's no `/dev/fb0`: it uses the KMS size and a GBM
  window handle when the probe found a screen, and the framebuffer as before otherwise. Under KMS `HST_WINDOW` is
  ignored (the GBM surface scans out at the screen's mode), as in the patch.
- `wgpu-hal` `egl.rs` and `mod.rs`: the patch's GBM platform display, the `GBM_SURFACE` / `AFTER_SWAP` hooks, and a
  presentable plus back buffer for GBM handles, taken as-is.
- The module is built on aarch64 Linux only, plus on any Linux for the tests.

## Decisions versus the patch

- `wanted()` no longer returns true just because `/dev/dri/card0` exists. The patch did that, which would reach every
  Linux box with a DRM card. Now a screen must be found.
- No `HST_KMS=0`: KMS is only tried where there's no `/dev/fb0`, so there's no framebuffer to fall back to, and ship
  builds drop `HST_` variables not on `dev_env`'s kept list (`crates/hst/src/main.rs`, not this task's file).
  `HST_FBDEV=0` (winit) still works.
- The patch's extra kept variables (`HST_PREWARM`, `HST_SCENE_CENSUS`, `HST_WEBGL2`) are not taken; they belong to other
  patches.
- The hooks are installed only on aarch64, because wgpu's GL backend is built only there.

## Checks

- `tools/check.sh -p hst-base kms`: 4 tests pass: `kms_probe_refuses_a_card_with_no_screen`,
  `kms_probe_refuses_a_screen_with_no_crtc`, `kms_probe_takes_the_preferred_mode_and_a_crtc`,
  `fbdev_asks_kms_only_without_a_display_or_framebuffer`.
- Real probe on this x86_64 desktop (ignored test `kms_probe_on_this_machine`, run with
  `cargo test -p hst-base --lib kms_probe_on_this_machine -- --ignored --nocapture`). Output:
  - `kms /dev/dri/card0: Err(NoScreen)`
  - `kms /dev/dri/card1: Err(NotMaster)` (Hyprland holds it, two monitors connected)
  - `kms probe: Err(NotMaster)`
  The real libdrm FFI read the card.
- `wgpu-hal` built with `--features gles` (in a copy outside the workspace): it compiles and the hooks are reachable.
- `fbdev.rs` type-checked on x86 by temporarily building it under `cfg(test)`: no errors or warnings.
- clippy clean on these files.

## Reproduction

Not reproduced. The bug (the game can't start on ArkOS, AmberELEC, or ROCKNIX without Sway) needs such a handheld, and
we have none.

## Not verified / not 1:1

- Nothing ran on a handheld. Not checked: the KMS modeset, the GBM surface, page flips, the EGL GBM platform, and the
  master check on ArkOS, where EmulationStation may still hold the display.
- Not compiled for aarch64: there is no aarch64-gnu target or cross toolchain here. The aarch64-only lines are the
  `hook()` pair and `fbdev.rs`; `fbdev.rs` was type-checked on x86 only.
- No pixel or frame-rate check.
- Rendering/platform work only. No gameplay or sim is touched, so no oracle or replay proof applies.

## Next step (human)

Someone with an ArkOS or AmberELEC handheld starts OpenTennis from PortMaster and reports whether it shows the match.
