# B1154: iOS Simulator validation errors from the warm-up seed

## Result

The iOS Simulator build no longer hits a wgpu validation error at start. The cause was the pipeline warm-up
record, not Bevy's bindless choice. An Apple device with no record of its own starts from a bundled seed. The seed
was recorded on an iPhone 18 Pro, which has features the simulator lacks. The fix leaves out any warm-up entry the
device can't make. Those entries stay in the record and are pruned on save as usual.

On the simulator 37 entries are fed and 59 are left out. On a real iPhone with every feature present nothing
changes. Only `crates/hst-base/src/pipelines.rs` changed.

A full run to the title screen with the final fix is not verified. See the last section.

## Cause

The first error was `Device::create_bind_group_layout, label = 'StandardMaterial'`. Binding 1 needs
TEXTURE_BINDING_ARRAY, which the simulator does not enable. It came about 1 s after start, and `gpu_recover` then
asked to quit. iOS ignores that request.

It is not Bevy's own choice. Bevy's `AsBindGroup` decides bindless from the device's enabled features. The game's
own StandardMaterial on the simulator is non-bindless: its shader takes the material as one constant buffer. The
bindless layout came from the warm-up record (`crates/hst-base/src/pipelines.rs`, P55/P145). Of the seed's 96
pipelines, 10 use a StandardMaterial layout with binding arrays. The seed is fed to the pipeline cache about 1 s in,
and creating those layouts failed validation.

## Reproduce (before)

- Build at main 6d4bd298 with `tools/ios-sim.sh build`. Install the app, load the ISO, and launch with
  `tools/ios-sim.sh run`.
- The app's Metal cache was seeded with T167's warm cache (`context/b1153/metalcache-bak1`). Without it the launch
  hits the B1153 Metal host crash before the feed.
- Log: `context/b1154/before.log`. It reads "96 recorded for this GPU". The record is fed at 1.03 s. The
  TEXTURE_BINDING_ARRAY validation error comes 25 ms later. Then `gpu_recover` reports "Quitting the application due
  to Validation RenderError".

## Fix

When the record loads, the warm-up skips entries the device can't make. The check follows what wgpu validates:

- Binding arrays, per layout entry. Texture and sampler entries need TEXTURE_BINDING_ARRAY. Buffer entries need
  BUFFER_BINDING_ARRAY. Storage buffers also need STORAGE_RESOURCE_BINDING_ARRAY.
- Pipeline features: unclipped depth, polygon line and point modes, conservative rasterisation, immediates, 64-bit
  vertex attributes, dual-source blending, and the features that some texture formats require.
- Sample count, for each colour and depth target. It is checked against the format features wgpu uses. These are the
  adapter's own when TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES is on or the device is downlevel. Otherwise they are
  the WebGPU guaranteed ones.

The log line now reads "pipelines: N recorded for this GPU (M left out: they need a feature it lacks)".

Two tests were added to `crates/hst-base/src/pipelines.rs`:

- `a_pipeline_the_device_cant_make_is_left_out`. With every feature on, the whole seed is fed. Without them the
  binding-array, unclipped-depth and 2x MSAA entries are left out, and the order is kept.
- `binding_arrays_need_their_features`.

`tools/check.sh -p hst-base pipelines` passes 6 tests.

## After

- Build 1, binding arrays only (`context/b1154/after.log`): 86 fed, 10 left out. The bindless error is gone. The
  DEPTH_CLIP_CONTROL error from the prepass pipeline with unclipped depth took its place.
- Build 2 (`context/b1154/after2.log`): 78 fed, 18 left out. The 2x MSAA error took its place: "Sample count 2 is
  not supported by format Rgba8Unorm on this device". The simulator supports 1 and 4.
- Build 3, final (`context/b1154/after3.log`, `after4.log`, `after5.log`; the last run used
  `HST_SYNC_PIPELINES=1`): 37 fed, 59 left out. No validation error in any of them.

In the before run, and in the partial runs, the seed's errors showed 25-30 ms after the feed. So the window after
the feed covered where they would have appeared.

## Not verified / not 1:1

- No full run to the title screen with the final fix. Every after run hit the B1153 Metal host crash
  (XPC_ERROR_CONNECTION_INTERRUPTED) 0.2-4 s after the feed. The logs end at 1.27 s, 1.23 s and 1.74 s, and the
  first run lasted about 5 s. None reached the title screen. The game's own pipelines did reach the title in
  B1153's warm runs.
- Shader-level features are not checked, for example a recorded shader definition that needs SHADER_F16. Only what
  wgpu validates on the pipelines and layouts is checked. None of the seed's errors came from shaders.
- No real iPhone run. Nothing changes there, since every feature is present. Per the AGENT.md rule, the device was
  not needed.
- Gameplay is untouched. This is warm-up only, so there is nothing to compare with the original.
- Captures are in `context/b1154/` (git-ignored).
