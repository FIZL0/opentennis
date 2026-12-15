# B1037 — cloud colours and the GL ES mesh bind-group cache (FINAL)

Task B1037 has two halves: cloud materials rebuilt every frame, and the mesh bind groups remade every frame on
GL ES. The R23 PortMaster review (research/journal/2026-12-09-r23-portmaster-patches, patch 2 "bind-groups")
said: take the cloud half as-is, and rework the mesh cache so it runs only where there are no storage buffers
(GL ES), then compare frames with and without it and A/B frame time on desktop and Android.

The first B1037 merge (6b8e6730) carried only B1038's commit 20d08e1d, so none of B1037 had landed. The person
running the run asked for the whole task (found by F116). This entry covers all of it.

## What changed

- `crates/hst/src/asset_write.rs` (new): `write_if_changed` writes an asset field only when the value differs.
  `clouds()` in `crates/hst/src/main.rs` uses it for each cloud part's colour. Bevy's `Assets::get_mut` marks the
  asset Modified even when the value is the same, which re-makes the material's uniform buffer and bind group
  (52 cloud materials a frame).
- `third_party/bevy_pbr/src/render/mesh.rs`: `MeshBindGroupCache`, a `Local` of `prepare_mesh_bind_groups`. It
  keeps the model-only, skinned and skinned-motion bind groups per metadata slab, keyed by layout id, model
  buffer + offset + size, metadata buffer and skin buffers. An entry unused for 8 frames is dropped. Holding the
  buffers keeps their ids from being reused, so a key can't match a recycled buffer.
- The cache is on only when the adapter's backend is GL (wgpu GL ES: the ARM Linux handheld builds, and WebGL2
  web builds, which have the same no-storage-buffer limit). `HST_MESH_BIND_CACHE=1` forces it on, `=0` off.
- This is our own rework of the idea. It is not the PortMaster code, which was process-wide and dropped entries unused for 8 calls.

## Reproduced

- Cloud half: yes. The tests in `asset_write.rs` show the old pattern marks the asset changed every frame:
  `get_mut_alone_marks_it_changed_every_frame` gives 3 Modified events in 3 frames with the same colour;
  `the_same_value_marks_nothing_changed` gives 0; `a_new_value_is_written_once` gives 1.
  Run: `tools/check.sh -p hst asset_write`, 3 pass.
- Mesh-cache half: a performance change, not a reproducible visible bug. Nothing to reproduce on screen.

## Checks (desktop)

Setup: AMD radeonsi GPU, Vulkan, 240 Hz display, dev profile with dependencies at opt-level 3. Captures are in
`context/b1037/run1/`.

- Desktop GL could not run. x86 builds don't compile wgpu's gles backend. With it added locally, GL on Wayland
  panics "Surface is not configured for presentation", and on XWayland "Fallback system failed to choose present
  mode ... Options: []". The same happens with the cache off, so that is a desktop GL problem unrelated to this
  task.
- Stand-in: Vulkan with `HST_CPU_PREPROCESS=1`. That is the same CPU-batched, uniform-skins path GL ES takes.
- Hit counts on that path (temporary log, removed): over a 40 s match with 4 bots, 32 bind groups were made,
  about 26,900 reused and 5 kept. That is about 3 a frame saved on desktop (one slab). GL ES makes about 426 a
  frame (PortMaster's number), so the GL ES saving is far larger.
- Frame comparison: `tools/shot.sh` at `--shot-at 12`, `HST_WEATHER_SEED=1234`, court 1, 4 CPUs. Three shots with
  the cache off, two with it on. Pixels differing by more than 8 (of 2048×1152):
  off1–on2 16, off1–off2 36, off1–off3 11,562, on1–on2 4,090.
  The shots differ only by real-time timing spread (a pose one frame apart). One cache-on shot matches a
  cache-off shot as closely as two cache-off shots match each other. Skinned players look right in crops.
- Frame time A/B: `tools/bench.sh` 45 s, twice each. The frame mean is pinned at vsync (4.17 ms) in every run.
  CPU ms per frame:
  - CPU preprocess off 4.66 / 3.18, on 3.38 / 4.64.
  - Vulkan default off 3.63 / 4.51, forced on 4.24 / 3.81.
  This is noise, a wash on desktop, as R23 predicted. Default desktop builds keep the cache off anyway.

## Not verified / not 1:1

- No GL ES run of the cache at all: desktop GL is broken here and there is no handheld. The handheld gain
  (about 14 ms a frame on a Cortex-A35, PortMaster's number) and a GL frame comparison are unmeasured. The
  GL-specific part (many slabs) was not exercised; only the same code on Vulkan's CPU-preprocess path was.
- Android A/B not run. Android uses Vulkan, so the cache never turns on there and Android's default behaviour is
  unchanged. An emulator's frame times wouldn't represent a phone.
- Desktop numbers are vsync-capped. CPU ms is the only signal, and it is within run-to-run noise.
- Rendering only. No gameplay, sim or RNG code was touched, so there is nothing to verify against the original
  game.
