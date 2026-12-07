# T142: play::snapshot::tests::save_run_restore_rerun memory report

## Question

The runner filed T142: "make the test play::snapshot::tests::save_run_restore_rerun stop growing: it held 1 GB in merge2 until the run's memory watch ended it".

Does this test allocate without bound, and does it need a code change?

## What the log shows

It is the same merge2 kill as T132 to T140. See `research/journal/2026-12-07-t136-resync-marker-views-memory/README-FINAL.md` for the log details (`context/notes/run.log`, memory watch, `min_free_mem_gb` 4 GB, the 1.2 GB binary picked as the biggest process, and the 15-character thread-name prefix `play::snapshot:` that makes every test in the binary look like the named one).

At 12:02:35 the memory watch ended pid 1695105, the whole `hst_play` debug test binary in merge2 (1.2 GB, the run's biggest process), with 3.7 GB free, under the 4 GB floor. At 12:02:36 it blamed 14 tests at once: every test the binary was running at that moment, all under `play::snapshot::`. That list includes `rerun_ticks_play_nothing_twice` (T140) and `receiver_gives_up_a_net_touched_serve` (T139).

## What the test does

It builds one match app, with no sound, and loads 1200 recorded pads from the fixture. Then, for each start in 300, 600 and 900:

- run up to `start`, and save a snapshot;
- run 300 ticks, collecting the state hashes;
- restore the snapshot, re-run the same 300 ticks, and compare the two hash lists.

After the three cases it restores the last snapshot, runs 300 idle ticks, and checks that the hashes differ from the recorded run.

All loops are fixed length. The only things kept are one snapshot and one 300-entry hash list (`last`), which is replaced each time, not appended to. Nothing grows per case.

## Measurements

On this branch, debug test binary, run alone with `--exact` from `crates/hst-play` with the ISO present:

- Passes in about 1.5 s.
- Peak RSS (VmHWM) 286 to 301 MB over 3 runs.
- RSS sampled every 0.5 s: about 270 to 285 MB, then 301 MB, then exit.
- `tools/check.sh -p hst-play save_run_restore_rerun`: passed.

This matches T140's note that the test peaks around 312 MB.

## Conclusion (no change)

Nothing in the test is unbounded, so no code change is made.

The real cause is agent-runner's `memory_watch`, outside this repo, as in T132 to T140. Under machine-wide memory pressure it ended the biggest process, and it named every test that was running in that binary.

## Not verified / not 1:1

None. No gameplay, rendering or sound behaviour was touched, and nothing was compared against the original.
