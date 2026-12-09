# B1002 — recover from a lost GPU device

Follow-up to B998: a Mali-G57 phone died about 5 s after the menu with wgpu `DeviceLost` "Out of memory". This task
makes the descriptor-pool fallback driver-agnostic and recovers from any device loss or OOM with lighter graphics.
There are no model or driver branches.

## Before

- Desktop forced loss (`HST_LOSE_DEVICE=6`, a test hook that calls wgpu `Device::destroy` at that many seconds and
  polls so the loss is reported) quit the game. Bevy's default render error handler exits on `DeviceLost`
  (`context/b1002/before/run.log`, no menu shot).
- Pool fallback: two new unit tests failed before (`context/b1002/before-hal.txt`) and 10 pass after
  (`context/b1002/after-hal.txt`).
- The phone crash itself was not reproduced (no device here).

## Part 1: descriptor pool fallback (`third_party/wgpu-hal/src/vulkan/descriptor.rs`)

- `OUT_OF_HOST_MEMORY` and `OUT_OF_DEVICE_MEMORY` from `vkAllocateDescriptorSets` count as pool refusals: the set
  is retried elsewhere, or in a smaller fresh pool.
- Other errors are logged at error level and mapped (`DEVICE_LOST` becomes `Lost`).
- The update-after-bind limit logs before returning `OutOfMemory`.
- A failing `vkFreeDescriptorSets` (lost device) logs instead of panicking.
- Test: `out_of_memory_allocation_is_a_pool_refusal`.

## Part 2: recovery (`crates/hst/src/gpu_recover.rs`, new)

- A Bevy `RenderErrorHandler`. On `DeviceLost` or `OutOfMemory` it drops the window surfaces and the frame's
  swapchain texture, recreates the device with the start's `WgpuSettings` (`RenderCreation::Automatic`), and lowers
  graphics one step: MSAA off; scale 100+ → 67 → 50 → 33 → 25; PS2-resolution mode off. It logs e.g.
  "graphics device lost: making the device again with lighter graphics: 100% → 67% scale, MSAA 4x → off (this
  session only)", then switches to a fresh main menu.
- Why the menu: the game's textures and meshes are RENDER_WORLD-only (no CPU copy after upload), so a new device
  cannot get them back. The fresh menu loads them from disc again.
- The lighter settings are a session-only cap, not saved to `settings.txt`. It is held each frame, because the menu
  and matches re-apply saved settings.
- More than 3 recoveries within 60 s quit with "graphics device lost 4 times within 60 s: quitting".
- Any other render error (validation, which is a bug of ours) still quits, as Bevy's default did.

## Fixes needed elsewhere for recovery

- `bevy_pbr` cluster buffers kept across frames (B468) belonged to the lost device and panicked. Now guarded with
  RenderDevice change detection.
- `hud_gamma` output pipeline ids were kept from the old pipeline cache, giving a black frame. Now re-made in
  `init_gpu_resource`.
- The glyph sheet cache (a process-wide static, B645) handed back a sheet whose pixels were gone, so menu text went
  missing. `glyph_sheet::forget()` now runs on recovery.

## After

- `context/b1002/after/menu.png`: the main menu complete (court, logo, "Press Enter", version) 14 s after a forced
  loss at 6 s. It matches `context/b1002/baseline/menu.png`.
- Four more runs at 6 s, and runs at 3 s, 10 s, and 6 + 12 s, all recovered.
- Runs at 2, 8, 14 and 18 s: three recoveries (67 → 50 → 33 %), then the burst quit (`context/b1002/burst`).
- No semaphore panic on exit after a loss. The B998 error lines "Not destroying a SwapchainAcquireSemaphore still in
  use…" appear instead.
- Unit tests: `tools/check.sh -p hst gpu_recover` (3), hst-play glyph, and hst-base hud_gamma all pass.
- Android (aarch64, `android` + `ship` features) builds: `context/b1002/android-build.txt`.

## Reproduced

- Yes, for the desktop forced loss (the brief's check).
- The phone's OOM itself, no.

## Not verified / not 1:1

- The phone: not run on the Mali-G57. A real OOM loss (hal `lose()`, reason Unknown) is reported immediately rather
  than on the next poll; that path was not exercised here.
- Recovery during a match: not tested. It abandons the match and goes to the main menu by design, because the
  match's GPU data cannot be restored.
- Other process-wide caches of RENDER_WORLD images besides the glyph sheet may exist (menu_art's in-flight builds,
  mods screens). They could show blank after a loss on screens not tested.
- One of about 15 recovery runs (`context/b1002/after-first`) logged a render-thread panic "Cannot get non-existent
  resource BufferId(36,2)" in the frame of the loss. The app kept running and recovered. Not reproduced in 14 later
  runs; cause not found.
- The exit code after the burst quit was 0 under `timeout` in the test script; not checked further.
- Recovery is not a gameplay change; replays and the sim are untouched.

## Spec review

Fresh reviewer, given the diff and the brief only. Fixed: when no mode can be left after a loss, a warning is logged instead of silently skipping the menu reload. Kept on purpose:
- OUT_OF_HOST/DEVICE_MEMORY count as pool refusals, as the brief asks ("any pool refusal retries smaller"). If the fresh, smaller pool fails too, OutOfMemory reaches the recovery path.
- The changes to the cluster, hud_gamma and glyph sheet are outside the files line, but recovery doesn't work without them.
- The session cap and the burst quit are what "drop to a lighter preset" needs to stick and to stay bounded.

Answered by the runs: the hook reaches the new device after a recovery (the 2,8,14,18 run reported all four losses). native.rs needed no change: every run exits after the loss, and the log shows B998's error lines instead of a panic.
