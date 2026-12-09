# T134: `a_bot_taking_over_plays_on` memory

Task: make test `play::snapshot::tests::a_bot_taking_over_plays_on` stop growing. It was filed as "held 1 GB in merge2 until the run's memory watch ended it".

## Finding

The test does not grow, so there was nothing to bound. The code is unchanged.

- Run log (`context/notes/run.log`, 2026-12-07 12:02:35): the runner's memory watch ended pid 1695105, the merge2 `hst_play` test binary. Its reason was "the run's biggest process (1.2 GB) with 3.7 GB of memory left, under `[run] min_free_mem_gb` (4 GB)". That is the low-free-memory rule, not the per-process cap.
- The runner then filed a task for every test thread running at that moment: 13 snapshot tests (T132–T144).
- 1.2 GB is the whole binary with several heavy tests in flight. It matches `heavy_tests`' BUDGET_MB (1200). It is not one test's growth.

## Measurements

Run alone, with temporary VmRSS sampling every 300 ticks (instrumentation reverted afterwards):

- rally case: ~170 MB
- receive case: ~203 MB, flat over 5400 ticks
- serve case: ~198 MB
- separate autoplayed match, 10800 ticks (the loop's full bound, no early break): flat at 143–147 MB

The test passes.

## Why it is bounded

Three cases, each at most 10800 ticks, one `App` per case, dropped at the end of its case. The heavy turn is taken with 470 MB.

## Next

- T132, T133 and T135–T144 are likely the same kill with the same attribution. Check each quickly before hunting for a leak.
- The fix belongs in agent-runner, a separate tool, not this repo. When the low-memory rule kills a test binary, it should not file a "stop growing" task for every running test. Either sample per-test growth, or file one task for the binary.

## Not verified / not 1:1

none (a test-infrastructure task, no gameplay).
