# R23 — MonkeyX's PortMaster patches (GitHub issue 10), reviewed (FINAL)

Source: `recipes/ports/opentennis` in monkeyx-net/PortMaster-Build-Templates (13 patches + `build.sh`), read in full on
2026-12-09. Their context: a 1 GB RK3326 / RK3566 / H700 handheld (Mali G31/G52, Cortex-A35/A53), the game on wgpu's
GL ES backend through our fbdev path (M155), ~25 fps on a BatleXP G350. They also note that the game "slows badly"
converting the European disc's 50 Hz tables to 60 Hz (his words: "60 hz to 50hz"; see *traj-cache*).

## How this was checked
- Each patch read against today's tree. Applied in `build.sh`'s order to a scratch worktree of current main: **all 13
  apply cleanly in that order** (three do not apply alone: `mali-wayland` and `post-filters` need `kms-display`,
  `low-memory` needs `memory-log`). A combined `cargo check -p hst -p hst-play` on that tree passes.
- Numbers below marked *theirs* are MonkeyX's from the patch comments or `build.sh` (RK3326/RK3566 hardware we
  don't have); *arithmetic* are sums I checked; nothing here is measured on a handheld. No frame-time A/B was run on
  desktop, Android or iOS: the render-side patches change where the CPU goes on a GL ES driver that is CPU-bound, which
  a desktop (Vulkan) or phone (Vulkan/Metal) doesn't show. Anything that matters to those builds says so.
- **Bit-exactness**: only `traj-cache` touches `hst-sim`; everything else is rendering, input, audio or build flags. No
  patch touches the sim's RNG, tick order or float code. `build.sh`'s `target-cpu=cortex-a53` keeps Rust's no-fusing
  rule, so float results stay the same (checked by reading, not by a replay run on ARM).

## Summary

| # | patch | what it buys | verdict |
|---|---|---|---|
| 1 | audio-frames | a device whose ALSA dies at 512 frames can play | **take as-is** |
| 2 | bind-groups | ~14 ms/frame CPU on a Cortex-A35 (*theirs*) | **cloud half: take; mesh cache: rework** (measure on Android first, keep it GL ES only) |
| 3 | fewer-draws | ~60 + 64 draws a frame | **morph half: take (after a B253 look); clouds half: rework into Court Life off** |
| 4 | gl-program-cache | first match of every launch no longer freezes ~20 s on Mali (*theirs*) | **take, then make it default on our GL path and prune old files** |
| 5 | kms-display | runs on ArkOS/AmberELEC/ROCKNIX without Sway | **rework** (its `wanted()` change reaches every Linux box with a DRM card) |
| 6 | loading-screen | loading screen can't last 90 s | **take as-is** |
| 7 | low-memory | 1 GB devices survive a match load | **trim: take; menu art K=2: rework (runtime, not const); glyph-sheet edit: skip** |
| 8 | mali-wayland | Mali EGL 1.4 under sway finds a GPU | **take as-is** (GL only) |
| 9 | memory-log | tells which start step eats memory | **take as-is** (+ Android) |
| 10 | post-filters | HUD encode skipped where there's no HUD | **early-out: take; `HST_LITE_POST`: skip** |
| 11 | sdl2-pads | pads through the CFW's SDL2 and its mappings | **rework** into a Cargo feature (never the default) |
| 12 | shadow-maps | 24 MiB (any platform) + 32 MiB (Shadows off) of GPU memory | **take as-is** — the one that helps phones |
| 13 | traj-cache | the PAL disc's minutes-long rebuild paid once | **rework** (data dir, solver-version key, integrity) |
| 14 | build.sh | smaller binary, a53 scheduling, trimmed Bevy features, lower caps | **item by item** (below) |

## 1. audio-frames — take as-is
- **What**: `AUDIO_FRAMES` env (default 512) sets the cpal fixed buffer in the bevy_audio fork. The fork's own comment
  already says "make it a setting if a device crackles at this size".
- **Gain**: none where 512 works; on AmberELEC's ALSA the stream dies without it. Latency vs. crackle trade only.
- **Risk**: none (default unchanged; unparsable value falls back to 512). Not touched by the sim.
- **Verdict**: take as-is. Not an advanced setting: the launcher sets it, a player never needs it.

## 2. bind-groups — cloud half take, mesh cache rework
- **What**: (a) `clouds()` writes a material colour only when it changed (`get_mut` marks a material changed, which
  re-makes its uniform buffer and bind group: 52 a frame, *theirs*). (b) A process-wide cache in the bevy_pbr fork's
  `prepare_mesh_bind_groups_for_phase` reuses the model-only / skinned / skinned-motion bind groups while the buffers
  they bind are the same (426 a frame re-made on GL ES, ~14 ms on an A35, *theirs*); entries unused for 8 calls drop.
- **Gain**: (a) free everywhere (a few `Vec4` compares; fewer uniform uploads also on desktop and phones). (b) the only
  patch aimed at the Mali CPU bound; on Vulkan/Metal, meshes share few slabs, so it should be a wash (hash per mesh
  slab instead of a bind-group create): unmeasured.
- **Risk**: visual none by construction (same buffers, same bindings); (a) is bit-identical colour. (b) lives in a
  `third_party/bevy_pbr` file other Bevy upgrades will conflict with, and a stale entry would show as wrong
  skinning/geometry, so it needs a frame-hash comparison. B253 morphs use a separate morph bind group, untouched.
- **Verdict**: take (a) as-is. (b) rework: keep it, but run only where the platform has no storage buffers (the GL ES
  path, the case it was written for), compare a match's frames with and without it, and A/B desktop + Android frame
  time. Queued as B1037.

## 3. fewer-draws — morph half take, clouds half rework
- **What**: (a) morphed effect parts are no longer `Visibility::Visible` + collapsed to a point while hidden (B253's
  cure for Bevy drawing a morphed mesh unmorphed on its first frame back); they hide with the effect like other parts.
  The patch's argument: `cpu_morph` (`effects.rs`) already removes the mesh's morph targets on every platform, so the
  GPU-morph descriptor race B253 worked around can't happen. (b) With Court Life off, every third cloud is kept (48 →
  16, two draws each).
- **Gain**: ~60 draws of nothing plus 64 (*theirs*, 0.13 ms CPU a draw on Mali). Desktop/phone: negligible; lower
  entity visibility work only.
- **Risk**: (a) true that `cpu_morph` strips targets (read: `effects.rs:167-184`, the test
  `cpu_morph_adds_the_weighted_targets` asserts `morph_targets().is_none()`), so B253's cause is gone — but the
  *symptom* (a disc flashing at full size on its first visible frame) must be looked at once, with a `--shot` of an
  impact right after un-hiding; `morph_on_cpu` has to have written the positions while hidden, and it runs regardless of
  visibility. (b) is a visible change (a third of the clouds), and `step_by(3)` after the sim's list is spawned keeps
  the RNG alone; but a visible-setting change needs the A/B shot first (memory *gfx-settings-must-show*).
- **Verdict**: (a) take after the B253 shot. (b) rework: make it part of Court Life off for every platform with an A/B
  shot, not a hidden `!g.scenery` trick in `clouds()`. Queued as R23-3.

## 4. gl-program-cache — take, then wire it
- **What**: GL ES programs (`glGetProgramBinary`) kept in the folder `WGPU_GL_PROGRAM_CACHE` names, one file per
  program named by an FNV hash of every stage's GLSL + GLSL version + `GL_RENDERER` + `GL_VERSION`; reloaded with
  `glProgramBinary`; a refused binary is deleted and compiled normally; writes are rename-atomic. The Mali blob has no
  shader cache: ~1 s a pipeline on a G31, a ~20 s freeze in the first match of every launch (*theirs*). Opt-in: with
  the variable unset nothing changes.
- **Gain**: that freeze, on every GL ES device (our fbdev Mali path, Linux handhelds, any Android that falls back to
  GL). None on Vulkan/Metal/DX12 (desktop and iOS): those have their own pipeline caches.
- **Risk**: visual none; sim none. A cache in a `third_party/wgpu-hal` fork. Files never pruned (one set per build and
  driver, so a long-lived install grows) and no cap.
- **Verdict**: take as-is and then (R23-4): turn it on by default on our GL path with the game's data dir as the
  folder, delete files of other build ids, and add it to M155's checks. Stall under the loading screen is fine
  (memory *stalls-under-cover-ok*); this is the in-match one.

## 5. kms-display — rework
- **What**: new `hst-base/src/kms.rs` (~470 lines): dlopens libdrm + libgbm, picks a connected connector, makes a GBM
  surface for EGL and flips pages after each swap (wgpu-hal `AFTER_SWAP` hook), one flip queued at a time. Hooks
  into `fbdev.rs`, wgpu-hal's egl.rs/mod.rs, and keeps `HST_` variables in ship builds. `HST_KMS=0` keeps fbdev.
- **Gain**: the game runs at all on CFWs whose GPU driver can't draw to `/dev/fb0` (ArkOS, AmberELEC): a platform,
  not fps. Nothing on desktop, Android or iOS.
- **Risk**: `fbdev::wanted()` now also returns true when `/dev/dri/card0` exists (and no display variables are set).
  Desktop Linux from a TTY, an SSH shell or an unattended runner shell (which lacks `WAYLAND_DISPLAY` here) with a DRM
  card then takes the fbdev+WebGL2-limits path (`graphics.rs:300` reads `wanted()` too), where before it went to winit.
  When `kms::open()` finds no screen and `/dev/fb0` is absent, `plugin` gets `None` for the size. Also a large
  unsafe-FFI file we can't test (no device).
- **Verdict**: rework. Gate it on `target_arch = "aarch64"` Linux, and make `wanted()` call the KMS probe so a
  machine without a connected KMS screen behaves as before; unit-test the probe's refusal. Queued as R23-5 (it can
  only be verified on a handheld; `--after` nothing, but a person with hardware must run it: noted in the task).

## 6. loading-screen — take as-is
- **What**: the loading screen's "600 frames" cap also ends at 10 s of wall time.
- **Gain**: at 60 fps the two are the same, so desktop/phones: none. At 7 fps (RK3326) the screen held 90 s.
- **Risk**: on a slow device the screen comes down while pipelines still compile (the stall shows in-match). That is
  better than 90 s of a still image, and the cold-cache case goes away with #4. `bevy::platform::time::Instant`
  is wasm-safe. Sim untouched.
- **Verdict**: take as-is.

## 7. low-memory — split
- **What**: (a) `trim()` calls glibc `malloc_trim(0)` at each mode switch and after a match start (glibc keeps freed
  menu/decode buffers; on 1 GB the next start then runs out). (b) menu-art `K` 4 → 2 for everyone (+46 MB → +8 MB at
  match start, *theirs*). (c) `glyph_sheet::scale()` always `K` (=2) and the baked sheet table renamed.
- **Gain**: (a) memory back to the system on Linux/glibc (also desktop Linux; the return costs one call under the
  loading screen). (b) the savings, at the price of looks.
- **Risk**: (b) is a visible change on desktop and 4K: menu art at half the resolution (the patch claims "still sharp at
  4K", unchecked). A compile-time constant, so the same binary can't have both. (c) is redundant: `low_memory()`
  already picks `K/2` where memory is short, and `build.sh` itself widens `low_memory()` to aarch64 Linux.
- **Verdict**: (a) take (it is already glibc-only by cfg). (b) rework: pick `K` at run time from `low_memory()` (needs
  `menu_art::K` out of a `const`: ~8 call sites). (c) skip. Queued as R23-6.

## 8. mali-wayland — take as-is
- **What**: in wgpu-hal egl.rs, a Wayland display with EGL 1.4 (the Mali blob under ROCKNIX's sway) goes through
  `eglGetDisplay`; Wayland windows count as presentable though their configs aren't NATIVE_RENDERABLE.
- **Gain**: "Unable to find a GPU" → runs, on that platform only. Nothing elsewhere: the new arm is reached only when the
  earlier Wayland arms (EGL 1.5 platform extension) don't match, and only on the GL backend.
- **Risk**: `presentable` is true for every Wayland GL window; a config that really can't present would error later,
  not at adapter time. Desktop uses Vulkan, unaffected.
- **Verdict**: take as-is; needs kms-display's code first, so it is landed after B1040 (the bundle task waits on it too).

## 9. memory-log — take as-is (+ Android)
- **What**: `stall::memory()` reads RssAnon/RssFile/MemAvailable from /proc; logged every 5 s with `HST_FPS` and per
  start step (steps over 4 MB / 8 MB).
- **Gain**: diagnosis only: which start step eats the 1 GB. No cost with `HST_FPS` unset (OnceLock check).
- **Risk**: none; `cfg(target_os = "linux")`. Note `target_os = "android"` is a different cfg, so Android gets nothing
  from it; extending the cfg to `any(linux, android)` is free and gives the phone builds the same log.
- **Verdict**: take as-is; fold the Android cfg into R23-6's task.

## 10. post-filters — split
- **What**: (a) the HUD composite shader returns the scene as is where the HUD alpha is 0. (b) `HST_LITE_POST=1` drops
  the match's frame persistence/sun-glare pass and the bars' glow.
- **Gain**: (a) by reading the shader: with `a = 0` the old path computed `enc(0)*0 + b*1` = `b`, so the early-out
  returns the same value (`dec(b)`), a free skip of an encode on most pixels; their own measure says (b) saves ~2 ms
  render time and "no fps gain" on RK3326.
- **Risk**: (a) none on the picture (identical arithmetic where `a = 0`); dynamic branch on a GPU, so only a gain on
  drivers that skip it. (b) a visible change (ghosting and glare gone, bars black) and one more env var.
- **Verdict**: (a) take as-is. (b) skip: no measured fps gain; if a low-end device later needs it, make it a Graphics
  setting with an A/B shot, not an env var. Landing: (a) goes in B1038 (check the HUD looks the same, then keep it); (b) is dropped.

## 11. sdl2-pads — rework into a Cargo feature
- **What**: replaces `sdl_pad.rs`'s static SDL3 with hand-written FFI to the system's libSDL2 game-controller API, and
  edits Cargo.lock to drop sdl3-sys. Done so the CFW's own `gamecontrollerdb` mappings (written for its SDL2) apply.
- **Gain**: pads on PortMaster devices that SDL3 doesn't map. Nothing for desktop, Android, iOS.
- **Risk**: as a replacement it would break every other platform's pad support (the SDL3 build is ours), and a hand-kept
  FFI copy of the event structs. Rumble, hotplug, tests change.
- **Verdict**: not as-is. Rework: `sdl_pad.rs` gains a `system-sdl2` Cargo feature (SDL3 stays the default), so the
  recipe flips a feature instead of patching an ever-changing file (no more rebase of a 500-line patch on
  every release). Queued as R23-7, low priority.

## 12. shadow-maps — take as-is
- **What**: Bevy always makes a 1024² × 6 point-light cube and a 2048² × 2 directional/spot depth array even when no
  light casts into them. The patch makes them 1×1 while their caster count is 0.
- **Gain** (arithmetic, Depth32F): the cube 1024·1024·6·4 B = **24 MiB**, and with Shadows Off the 2048·2048·2·4 B =
  **32 MiB**. Since the game has no point lights (P42), the 24 MiB are freed on **every** platform and preset, phones
  included; the 32 MiB at Shadows Off (the LOWEST preset). On Mali it is system RAM. Not measured against the
  allocator report (`HST_FPS`'s `gpu at …` line) here.
- **Risk**: visual none while nothing casts. When a light starts casting (the settings change), the textures reallocate
  at full size on the next prepare: a one-frame hitch at a settings change, not in a match. Bevy-upgrade conflict in a
  forked file.
- **Verdict**: take as-is, then confirm with `generate_allocator_report` before/after on desktop. Queued as R23-8
  (verification only).

## 13. traj-cache — rework
- **What**: the PAL disc's `TRAJ` tables are re-solved at 60 Hz (`regen::rewrite`, M170: "about 2 s per archive on
  threads" on desktop, minutes on a 4-core A35). The patch writes each rebuilt archive to `cache/traj60/` and reads it
  back, keyed by archive name and the disc bytes' hash.
- **Gain**: PAL players on every platform pay it once per character, not every launch. This is also what MonkeyX's
  remark in the issue ("slows badly converting 60 Hz to 50 Hz") refers to.
- **Risk** (sim, so the strict one): (1) the key hashes the *disc bytes* but not the solver: a fix to the rebuild
  (`v1` is hand-kept) would keep serving the old tables, and two netplay peers with different cache contents would
  desync. (2) a truncated or hand-edited file is trusted (no length/hash). (3) the path is relative to the cwd, so it
  litters wherever the game starts, and fails silently on Android/iOS/web (sandbox). Replay bit-exactness: the cache
  only stores what the same code would return.
- **Verdict**: rework: store in the game's data dir, key by archive + disc hash + the solver's own version constant (or
  the build's commit), verify length and a checksum on load, and test that a cache hit equals a fresh build byte for byte
  (`regen.rs` tests). Queued as R23-9.

## 14. build.sh — item by item
- **aarch64-only recipe, tarball, libtheoradec, rustup, `HST_COMMIT`** — their packaging; nothing for us to take.
- **Bevy features list trimmed** (no gltf, scenes, animation, gizmos, AA, tonemapping LUTs, ktx2, sysinfo, picking…)
  → fewer plugins/LUT uploads at startup, smaller binary. **Take, after a feature audit**: our own code uses
  `Tonemapping::Linear` (three places, P143), which needs no LUT, so it is plausible, but desktop/Android/iOS need a
  full match + menu run with it. Queued as R23-10.
- **wgpu gles-only** — right for their binary only; we ship Vulkan/Metal/DX12. **Skip** for the product.
- **LTO fat, codegen-units=1, `panic=abort`** — they need it for GitHub's 100 MB limit. `panic=abort` is **skip**:
  `hst-base/src/mods.rs:2870` runs mod code under `catch_unwind`, and abort turns such a panic into a crash. Fat LTO
  + 1 CGU: worth a size/speed A/B for the release builds (build time cost): R23-10.
- **`target-cpu=cortex-a53`, `relocation-model=static`, `-outline-atomics`, no unwind tables** — good for that ARM
  family only; **skip** for generic aarch64 (Android, Apple Silicon): it would mis-schedule for other cores. Keep as the
  PortMaster recipe's own flags.
- **`low_memory()` extended to aarch64 Linux** (also the 512 px texture cap) — would hit Raspberry Pi 5 / ARM desktops
  too. **Rework**: key it on installed RAM (`/proc/meminfo` MemTotal < 2 GB) so a 1 GB handheld gets it, an 8 GB ARM
  desktop doesn't (R23-6).
- **`KEEP_MODELS` 6 → 3, `KEEP_PNGS` 48 → 12** (~35 MB) — cheap, but a visible stutter when scrolling the select
  screen on a roomy machine. **Make it follow `low_memory()`** (R23-6).

## Queue
Filed with `agent-runner plan add` (the "R23-n" labels above map to these): B1037 bind groups (R23-1/2), B1038 draws
and clouds (R23-3), B1039 GL program cache (R23-4), B1040 KMS gate (R23-5), B1041 low-memory split (R23-6), B1042
`system-sdl2` feature (R23-7), B1043 shadow-map memory check (R23-8), B1044 PAL table cache (R23-9), B1045
build-flag audit (R23-10), plus the take-as-is bundle (audio-frames, loading-screen, mali-wayland; waits on B1041).

## Not verified / not 1:1
- Nothing was measured on desktop, Android or iOS (task asked "where you can"): the GPU-memory line and the PAL rebuild time are the cheap desktop measurements, left to B1043/B1044.
- No patch was run on a handheld, Android or iOS: every fps/ms/MB figure marked *theirs* is MonkeyX's, not ours.
- Desktop frame times and the GPU memory with and without each patch were not measured (no frame A/B run: only the
  scratch application and a type-check of all 13 together).
- B253's flash with `fewer-draws` applied, and the "still sharp at 4K" claim for menu art at K=2, were not looked at.
- Replay bit-exactness was reasoned from the diffs (only `traj-cache` is in `hst-sim`); no replay test was run with
  any patch applied.
- Combined `cargo check -p hst -p hst-play` of all 13 applied in order on current main: passed (debug, desktop, 2m11s). It type-checks the desktop cfg only: the GL ES, KMS and aarch64 code was not compiled for ARM.
