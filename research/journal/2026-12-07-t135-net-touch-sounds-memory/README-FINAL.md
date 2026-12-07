# T135 — `play::snapshot::tests::a_net_touch_sounds` "growing to 1 GB"

## Finding

The test does not grow. Run alone (the hst-play test binary, VmHWM sampled every 50 ms) it peaks at 159–166 MB
and passes in 1.5–1.6 s, three runs. Its loop is capped at 3000 ticks and returns at the first net touch.
Every snapshot test measured alone: 7–387 MB, all done within 13 s, none unbounded.

## What happened in merge2

agent-runner's memory guard (run.log, 2026-12-07T12:02:35) ended the run's biggest process: the whole
`hst_play` test binary at 1.2 GB. The machine had 3.7 GB free, under `min_free_mem_gb` 4 GB, because other
slots' rustc builds were using memory. The runner then filed a task for each of the six tests running at that
moment, including trivial ones (`hash::tests::values_hash_apart`, `b742::…`). Naming this test was a
misattribution.

## Real cause of the 1.2 GB

The snapshot tests run together (5 test threads) and peak at 1.23 GB. The tests built on `app()`
(`a_rollback_with_other_cosmetics_keeps_the_hash` 384 MB, `rerun_ticks_play_nothing_twice` 387,
`save_run_restore_rerun` 305, `run_restarts_after_a_whiff` 304, `approach_runs_its_frames_then_locks` 303) took
no heavy turn (T123's `heavy_tests`). So they overlapped freely with each other and with the `match_app` tests.

## Change

`app()` now takes a heavy turn of 390 MB. Snapshot module run together afterwards: 1085 MB and 1002 MB peak
(two runs), 13/13 pass, 25–27 s instead of 21 s.

## Not verified / not 1:1

- No gameplay change; nothing to check against the original (test harness memory only).
- merge2's exact conditions were not reproduced (machine-wide memory pressure from other slots). The remaining
  ~1 GB is within the heavy-turn budget (1200 MB) by design.
- The runner filing tasks for every running test is agent-runner's behaviour, outside this repo.
