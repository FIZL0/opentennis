# B1039 — keep linked GL programs on disk (GL ES path)

## What

Keep linked GL programs on disk by default on the GL ES path, in the game's data folder, and delete other builds'
files, so the first match of a launch stops freezing on Mali handhelds (R23 journal, patch 4).

On GL ES, wgpu compiles and links every render program the first time it is used. On Mali (ARM Linux handhelds)
that is roughly a ~20 s freeze in the first match of every launch, about 1 s per program. Mali's driver keeps no
shader cache of its own, so nothing survives a restart.

## How it was reproduced

The game's window can't present on desktop GL here: Mesa EGL reports no present modes ("Fallback system failed to
choose present mode ... Options: []"), on both Wayland and XWayland and on either GPU. GL ES is only built for
aarch64 Linux, and a repro-only Cargo edit that turned it on was reverted. So the bug was reproduced at the wgpu
layer instead, with a headless scratch program (kept in the session scratchpad, not committed):

- 40 different render pipelines on wgpu's GL backend.
- Mesa's own shader cache off (`MESA_SHADER_CACHE_DISABLE=true`), since Mali's blob keeps none.
- Launched twice.

Base code:

- Launch 1: 72.0 ms total, slowest pipeline 1.51 ms.
- Launch 2: 61.2 ms total, slowest pipeline 1.20 ms.
- Everything compiled again on launch 2; nothing was on disk.

## Fix

Patch 4 (gl-program-cache) from MonkeyX's PortMaster recipe (`monkeyx-net/PortMaster-Build-Templates`,
`recipes/ports/opentennis/gl-program-cache.patch`, fetched 2026-12-09) is applied as-is to
`third_party/wgpu-hal/src/gles/device.rs`. It saves linked GL programs with `glGetProgramBinary`, one file per
program. The file name is an FNV-1a hash of the stages' GLSL, the GLSL version, `GL_RENDERER` and `GL_VERSION`.
Programs are reloaded with `glProgramBinary`. A binary the driver refuses is deleted and the program compiled.
Writes are rename-atomic. The folder comes from `WGPU_GL_PROGRAM_CACHE` (empty means off).

Our additions:

- `crates/hst/src/gl_programs.rs`: `use_data_folder`, called in `main.rs` `start()` before the renderer is created.
  Unless `WGPU_GL_PROGRAM_CACHE` is already set, it points the variable at
  `<data folder>/cache/gl-programs/<build id>` (for example `2.3.0-abc1234`). It then deletes every other entry in
  `cache/gl-programs`, which are other builds' files.
- Only wgpu's GL ES backend reads the variable (ARM Linux handhelds, GL Android). Vulkan, Metal and DX12 don't.
  It is not compiled for wasm.

Bug found in the patch while testing, and fixed here: when the driver refuses a binary (unknown format, so
`GL_INVALID_ENUM` stays pending), glow's `get_program_binary` saw that pending error and returned `None`. The
recompiled program was therefore not written back until the next launch. The fix drains `glGetError` after a
refused binary.

## Checks

- Headless repro, after the patch: launch 1 70.4 ms total, slowest pipeline 1.46 ms, and 42 programs compiled and
  saved (40 + wgpu's internal ones). Launch 2: 23.9 ms total, slowest pipeline 0.17 ms, all 42 loaded from cache,
  0 compiled.
- Corrupted file, before the error-drain fix: the file was recompiled but not re-saved (41 files left). After the
  fix: recompiled and re-saved in the same launch (42 files), and the next launch loaded all 42 from cache.
- Game side: a release `hst` launch (desktop, Vulkan) with a scratch data folder holding
  `cache/gl-programs/2.2.0-deadbeef/` printed "gl programs: 1 other build(s)' programs deleted", and that folder
  was gone afterwards.
- `tools/check.sh -p hst gl_programs`: 2 passed (build folder naming; prune keeps only this build).

## Not verified / not 1:1

- Not run on a Mali handheld (no hardware). The ~20 s freeze and ~1 s per program are MonkeyX's figures, not ours.
- Desktop radeonsi times are tiny, so only the compile-vs-load ratio shows here.
- The full game was not run on GL ES at all, because desktop GL can't present in this environment.
- Android GL fallback not tried.
- M155's checks don't list the cache yet. R23 suggested adding it; that is not on this task's files, so it is left
  for later.
- Reproduced: yes, at the wgpu layer, not in the game on a handheld.
- Gameplay untouched (rendering only). Not 1:1 with anything: the cache only stores the driver's own compiled
  output, and a driver that accepts a stale file could draw wrongly; files are tied to the driver's renderer and
  version strings, so a driver update recompiles.
- The folder is set and other builds' folders pruned on every native build, not only when the GL ES backend ends up
  chosen (the backend isn't known before the renderer starts); Vulkan/Metal/DX12 never read it. Two builds sharing one
  data folder at once (runner slots) delete each other's folder at start: the cost is a recompile, files are written
  rename-atomic so none is ever half there.
