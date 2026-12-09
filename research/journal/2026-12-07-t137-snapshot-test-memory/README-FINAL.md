# T137 play::snapshot test memory

## What was going on

`play::snapshot::tests::a_rollback_with_other_cosmetics_keeps_the_hash` held about 1 GB in the merge2 run, until the run's memory watch ended it. Measured alone (VmHWM sampled every 0.5 s), it is not a leak. It peaks at about 400 MB within 10 s and stays flat to the end of its 9.9 s run. It builds two match worlds (`app()` twice), about 200 MB each.

The other `app()`-based snapshot tests alone peak at 136 to 397 MB. The two-world rerun_ticks_play_nothing_twice is the biggest (397 MB); the one-world rally tests (save_run_restore_rerun, approach_runs_its_frames_then_locks, run_restarts_after_a_whiff) about 313 MB.

The cause is the test harness. `app()` in snapshot.rs's tests took no T123 heavy turn (only `match_app` did, at 470 MB), so these tests overlapped freely. The memory watch names threads by their first 15 characters ("play::snapshot:"), so the whole group's total was charged to this one test. Same pattern as T122 and T64.

## Fixed

- `app()` in `crates/hst-play/src/play/snapshot.rs` takes a heavy turn of 320 MB (`crate::play::heavy_tests::take(320)`).
- The two two-world tests (this one and rerun_ticks_play_nothing_twice) take 400 MB first. A thread keeps the first turn it takes.

## Checked

- The whole `play::snapshot::` group (13 tests) at --test-threads=16: binary peak 1.74 GB before, 1.19 GB after (budget 1.2 GB).
- All 13 pass, 26.6 s.

## Not verified / not 1:1

- none (test-harness change only, no gameplay).
