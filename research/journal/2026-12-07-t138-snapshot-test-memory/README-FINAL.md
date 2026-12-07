# T138 — snapshot match tests take heavy turns

## Trigger

The run's memory watch ended the `hst_play` test binary in merge2 (run.log, 2026-12-07 12:02:35): it was at 1.2 GB with 3.7 GB free. Thirteen `play::snapshot` tests were running in it at that moment. All thirteen were filed as tasks.

## Finding

`play::snapshot::tests::approach_runs_its_frames_then_locks` does not grow. Run alone it loads to about 311 MB within 1 s and stays flat at 311 MB for the whole recording (3.6 s, four approaches). Its loop is bounded by the recording's frames.

Peak RSS of the other snapshot tests, run alone:

- `rerun_ticks_play_nothing_twice`: 384 MB (builds two match apps)
- `a_rollback_with_other_cosmetics_keeps_the_hash`: 384 MB (builds two match apps)
- `save_run_restore_rerun`: 303 MB
- `run_restarts_after_a_whiff`: 302 MB
- the others: about 150 MB each

## Cause

The shared test helper `app()` in the snapshot tests builds a whole match. It took no heavy turn, so it was not counted against T123's `heavy_tests` budget of 1200 MB. Only `match_app` took a heavy turn (470 MB). A dozen snapshot tests therefore built their apps at once, and the binary went past 1 GB.

## Fix

`crates/hst-play/src/play/snapshot.rs` (tests only):

- `app()` takes a heavy turn of `APP_MB = 310`.
- The two tests that build two apps take `TWO_APPS_MB = 390` first. A held turn is kept, so the bigger one goes first.

## Result

- Peak RSS of the `play::snapshot` group: 1580 MB before, 1154 MB after (inside the 1200 MB budget).
- All 13 snapshot tests pass: `tools/check.sh -p hst-play play::snapshot`.

## Not verified / not 1:1

none (test-harness memory only; no gameplay change, nothing to compare with the original).
