# T141 — run_restarts_after_a_whiff memory check

Task: make `play::snapshot::tests::run_restarts_after_a_whiff` stop growing. It was reported holding 1 GB in merge2
until the run's memory watch ended it.

## Measured

- Alone, the built test binary with `--exact play::snapshot::tests::run_restarts_after_a_whiff`, RSS sampled every
  0.5 s: 41, 269, 285, 297, 303 MB, then flat at 303 MB until the end (~7 s; peak VmHWM 310 MB).
- The test plays all of `fixtures/round1.bin` once. The only per-tick allocation is a clone of the player array, dropped
  each tick. Nothing grows.
- For comparison, `approach_runs_its_frames_then_locks` (same fixture, same app) peaks at 315 MB.

## Run log

- `context/notes/run.log` 2026-12-07T12:02:35: the run's memory watch ended the whole `hst_play` test binary in merge2
  (1.2 GB used, 3.7 GB free, under the 4 GB min_free_mem_gb). It blamed every test running at that moment (12 snapshot
  tests), this one among them.
- Same finding as T139 and T140: the watch reacts to the whole binary under machine-wide low memory, not to this test.

## Existing guard

- The test already takes a 390 MB heavy turn (`crate::play::heavy_tests::take(390)`, from T135), which bounds how many of
  these run at once.

## Change

- No code change. The test stays as it is.

## Not verified / not 1:1

- none (a test-memory check; nothing to compare with the original).
