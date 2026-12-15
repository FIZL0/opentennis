# B1046 — MonkeyX's audio-frames, loading-screen and mali-wayland patches, taken as they are (FINAL)

Source: patches 1, 6 and 8 of R23 (`audio-frames.patch`, `loading-screen.patch`, `mali-wayland.patch`) from
`recipes/ports/opentennis` in monkeyx-net/PortMaster-Build-Templates, fetched on 2026-12-09. The verdicts are in
`research/journal/2026-12-09-r23-portmaster-patches/README-FINAL.md`, sections 1, 6 and 8.

## What landed
- All three applied with `git apply` on main, after B1040 and B1041. The `mode.rs` hunks applied with offsets of 2 and 9
  lines. The code is unchanged from the patches.
- **audio-frames**: `AUDIO_FRAMES` env sets the bevy_audio fork's cpal fixed buffer (default 512; an unparsable value
  gives 512).
- **loading-screen**: the 600-frame cap also ends at 10 s of real time (`bevy::platform::time::Instant`, started at the
  first frame after the mode is built). New test file `crates/hst-play/src/mode/loading_tests.rs`, hooked into `mode.rs`
  as a `cfg(test)` child module. Tests: `a_compiling_pipeline_holds_the_loading_screen` (the screen stays up 20 frames
  while a pipeline compiles) and `the_loading_screen_comes_down_after_ten_seconds`.
- **mali-wayland**: in `third_party/wgpu-hal/src/gles/egl.rs`, a Wayland display whose EGL lacks the platform extension
  (EGL 1.4, the Mali blob under ROCKNIX sway) goes through `eglGetDisplay`, and Wayland windows count as presentable.

## Checks
- **audio-frames, desktop**: PipeWire 1.6.12, debug build, `AUDIO_FRAMES=2048 HST_MENU=1 hst <iso>`, read with `pw-dump`
  while running. The game's `alsa_playback.hst` node had `node.latency` 512/44100 before the patch and 2048/44100 after.
- **loading-screen**: a slow reproduction of the second test (one frame, sleep 10.1 s, one frame, with a pipeline stuck
  compiling) failed on main's code ("still up after 10 s and 2 frames") and passed with the patch. The committed test
  moves the first frame's time back 10.1 s instead of sleeping, so it runs fast.
- **mali-wayland**: builds on desktop Linux (`gles` feature on); `tools/patches.py` clean.
- **Desktop GL check, attempted**: `WGPU_BACKEND=gl hst <iso> --shot` panics "Unable to find a GPU!" both with and without
  the `egl.rs` patch (checked by reverting it and rebuilding). That is a pre-existing desktop condition, not this patch.
  The desktop default (Vulkan) is unaffected.

## Not verified / not 1:1
- **mali-wayland**: not reproduced or verified. It needs a Mali-blob handheld under ROCKNIX sway (EGL 1.4), which we don't
  have. Desktop Mesa has EGL 1.5 with the platform extension, so the new arm is never reached here. MonkeyX or the
  person with the device must try it.
- **audio-frames**: only shown that the buffer size follows the variable on desktop. The AmberELEC stream death it fixes
  was not reproduced (no device).
- **loading-screen**: shown by unit test, not on a 7 fps device.
- Gameplay is untouched (audio, render backend and loading screen only), so no replay test was needed.
