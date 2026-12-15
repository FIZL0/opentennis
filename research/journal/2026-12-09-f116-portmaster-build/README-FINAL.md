# F116 — Build option A of K25 (PortMaster patches) (FINAL)

The person approved option A on K25's page (https://claude.ai/artifact/XvdkgjgE7XszjYPKz8Wcez): everything R23
recommends (`research/journal/2026-12-09-r23-portmaster-patches/README-FINAL.md`).

The build tasks R23 filed had already run by the time F116 started. Status checked against main on 2026-12-09:

- **Landed**:
  - B1038: morph parts hide with their effect, Court Life off keeps a third of the clouds, HUD alpha-0 early-out
    (it reached main through task/B1037's merge).
  - B1039: GL program cache on by default.
  - B1040: KMS on aarch64 Linux only.
  - B1041: low-memory split (malloc_trim, run-time menu art scale, <2 GB RAM rule, fewer previews, Android memory log).
  - B1042: system-sdl2 Cargo feature.
  - B1043: 1x1 shadow maps while nothing casts.
  - B1044: PAL 60 Hz table cache in the data folder.
  - B1045: Bevy feature trim; panic=abort kept out.
  - B1046: take-as-is bundle (audio-frames, loading-screen 10 s cap, mali-wayland).
  - B1053: system-SDL2 builds skip the built-in SDL3.
- **Open**: B1037 (cloud colours only written when changed, plus a GL ES-only mesh bind-group cache). Nothing of it is
  on main: its merge carried B1038's commit only. The person answered "File the rest as a task", and B1037 is open
  again in the queue with a note that the whole task is still to do. F116 did not do it here: B1037 is its own open
  task with the same files, and doing it in F116 too would duplicate it and conflict when a runner slot picks B1037.
- **Waiting**: B1055 (fat LTO + 1 codegen unit measurement, follow-up to B1045) is waiting on the runner's memory
  limit, raised to 16 GB.
- **Skipped as R23 said**: HST_LITE_POST, the glyph-sheet edit, gles-only wgpu, panic=abort, cortex-a53 flags.

F116 changes no code. What is left of option A is B1037.

## Not verified / not 1:1
F116 ran nothing on a handheld, desktop A/B or phone; it only checked task status and git history. Each build task's
own journal lists what it verified. Nothing here touches gameplay, so no proof against the original applies.
