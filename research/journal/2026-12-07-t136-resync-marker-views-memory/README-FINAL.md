# T136: play::snapshot::tests::a_resync_keeps_the_local_marker_views memory report

## Question

The runner filed T136: "make the test play::snapshot::tests::a_resync_keeps_the_local_marker_views stop growing: it held 1 GB in merge2 until the run's memory watch ended it".

Does this test grow without bound, and does it need a code change?

## What the log shows

`context/notes/run.log` (2026-12-07T12:02:35):

- The memory watch killed the whole `hst_play` test binary in merge2 (`hst_play-055d154ee0e6062f --skip play::netplay::`) at 1.2 GB resident.
- It was picked as "the run's biggest process" while only 3.7 GB was free, under `min_free_mem_gb` 4 GB.
- Parallel rustc builds were using the memory. Earlier kills in the same log were hst_base and hst rustc processes.
- So the binary was not over the per-process cap. It was picked because it was the biggest process while free memory was low.
- The watch names tests from the binary's thread names. Linux cuts thread names to 15 characters, so every thread shows as `play::snapshot:`. The watch filed all 13 tests with that prefix (T132 to T144), whether they were running or not. The named test is a guess.

## Measurements

On this branch, debug test binary, run from `crates/hst-play` with the ISO present:

- The test alone: passes in 0.8 to 1.8 s. Peak RSS (VmHWM) 145 to 158 MB over 6 runs, steady from run to run.
- All 13 `play::snapshot` tests together, `RUST_TEST_THREADS=8`: pass in 12 to 19 s. Peak 1.7 GB, about 130 MB per match app. This is in line with the 1.2 GB seen in merge2.

## Conclusion (no change)

The test runs 30 ticks, then one encode/decode, then compares the views lists. It has no loop or list that grows per case. Nothing is unbounded, so no code change is made.

The real cause is in agent-runner's `memory_watch`, outside this repo. It picks the biggest process under memory pressure, even a normal multi-threaded test binary. It also names every test that shares the 15-character thread prefix. The other T132 to T144 tasks from the same kill are probably the same false alarm.

## Not verified / not 1:1

None. No gameplay or rendering was touched, and nothing was compared against the original.
