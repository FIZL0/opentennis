# T140: play::snapshot::tests::rerun_ticks_play_nothing_twice memory report

## Question

The runner filed T140: "make the test play::snapshot::tests::rerun_ticks_play_nothing_twice stop growing: it held 1 GB in merge2 until the run's memory watch ended it".

Does this test allocate without bound, and does it need a code change?

## What the log shows

It is the same merge2 kill as T132 to T136. See `research/journal/2026-12-07-t136-resync-marker-views-memory/README-FINAL.md` for the log details (`context/notes/run.log`, memory watch, `min_free_mem_gb` 4 GB, the 1.2 GB binary picked as the biggest process, and the 15-character thread-name prefix `play::snapshot:` that makes every test in the binary look like the named one).

## What the test does

It builds two match apps, each with a test sound mixer (court 1 bank, gallery bank). Then:

- App A runs 900 recorded ticks straight through.
- App B runs 300 ticks. Then, on every tick, it saves a snapshot, keeps at most 8 in a deque, restores the oldest, and re-runs 8 ticks.

All loops are fixed length: 900 pads, and the deque is capped at 8. Nothing grows per case.

## Measurements

On this branch, debug test binary, run alone from `crates/hst-play` with the ISO present:

- Passes in 3 to 5 s.
- Peak RSS (VmHWM) 392 to 396 MB over 4 runs.
- RSS sampled every 0.5 s: 28 MB, then 302 MB, 377 MB, 395 MB, then flat until exit.
- For comparison, `save_run_restore_rerun` (one app, no sound) peaks at 312 MB. The extra comes from the second app plus the disc's sound banks, loaded once.

The test mixer has no audio output, so its queued plays are never drained by rendering. That list is bounded by the ~900 ticks and holds a few hundred small entries. It is not a source of hundreds of MB, and RSS stays flat.

## Conclusion (no change)

Nothing in the test is unbounded, so no code change is made.

The real cause is agent-runner's `memory_watch`, outside this repo, as in T132 to T136. It picked the biggest process under memory pressure, and it named every test that shares the 15-character thread prefix.

## Not verified / not 1:1

None. No gameplay, rendering or sound behaviour was touched, and nothing was compared against the original.
