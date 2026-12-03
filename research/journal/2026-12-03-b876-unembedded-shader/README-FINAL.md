# B876: older build skips shaders a newer pipelines.json records but it never embedded

## What was wrong

- An older build reading `pipelines.json` (the recorded pipeline list used to pre-warm shaders), written by a newer build, logged `Path not found: hst_base/shadow/players.wesl` every frame.
- Cause: the pre-warm called the asset server's load on a recorded `embedded://` shader path that this binary never embedded.

## Fix

- `crates/hst-base/src/pipelines.rs`: when a recorded shader path is `embedded://` and the asset server has no handle for it yet, the pre-warm first asks this build's embedded asset source whether the file exists. That read is of the in-memory embedded source, so it is ready at once.
- If the file is not there, the pipeline is skipped and counted as skipped, like any shader not in this build. No load is started and nothing is logged.
- It compiles normally later if the game itself ever asks for it.

## Test

- `a_shader_this_build_never_embedded_is_left_out`: a record entry naming `embedded://hst_base/nope.wesl` is skipped, and the asset server has no handle for it afterwards (nothing loaded). An embedded path this build does have still loads.
- `tools/check.sh -p hst-base pipelines`: 4 tests passed.

## Not verified / not 1:1

- Not run as an actual older binary against a newer `pipelines.json` in the live game. The unit test covers the path. This is renderer-side, not gameplay, so no PCSX2 comparison applies.
- Only `embedded://` paths are checked. Other asset sources still load as before (none are recorded today).
