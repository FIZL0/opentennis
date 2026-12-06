# T63: the jittery touch stick test doesn't grow

The task said `play::netplay::tests::a_jittery_touch_stick_changes_its_pad_rarely` held 8 GB in s3 until the run's
memory watch ended it. It doesn't. The watch ended a different thing, and the runner then pinned the same wording on
every netplay test that was still unfinished.

## What the run log says

`context/notes/run.log` in s3 (2026-12-06T18:05:22): the watch ended an hst-play test binary at 7.6 GB, past
`proc_max_gb` (8 GB). That binary was started from the crate folder (`../../target/debug/deps/hst_play-…`) and ran the
whole `play::netplay::` module in one process. The runner then named every netplay test still unfinished as "the test
it was running" (61 names) and filed one task for each. T62–T122 all carry the same wording.

## Findings

- Measured on its own (debug build, binary hash b7d13a0dbcbee95b): this test peaks at **44 MB** and finishes in under
  0.01 s. It runs 600 ticks on a two-entity World plus a fixed-size 4-seat stick resource. Nothing in it can grow.
- Each of the 61 netplay tests on its own, under a 3 GB address-space cap: all pass. The biggest peaks are the match
  tests that build several peers' worlds:
  - `a_japanese_disc_plays_a_us_hosts_match`: 948 MB
  - `a_us_disc_plays_a_japanese_hosts_match`: 947 MB
  - `a_dropped_match_resumes_from_the_lobby`: 804 MB
  - `a_resumed_match_takes_a_changed_character_at_the_saved_score`: 794 MB
  - `four_peers_on_a_bad_network`: 688 MB
  - most others: 370–670 MB
  None of them grows, and each frees its memory when it ends.
- The whole module in one process:
  - 8 threads (`RUST_TEST_THREADS=8`): 4.6 GB peak, 79 s.
  - 16 threads (libtest's default on this machine, which is its nproc, when run without `tools/check.sh`): 7.4 GB peak,
    44 s.
  The 7.6 GB kill was 16 match tests running at once. It was not a leak.

## Verdict

No change to this test or to the code. The real cause is how many match worlds run at once in one test process. That
is filed as a follow-up: **T126** (`crates/hst-play/src/play/netplay.rs`, after T63), which caps how many netplay
match tests build their peers' worlds at the same time.

The sibling tasks T62–T122 rest on the same misattribution. Each one's test should be checked against the numbers
above (most likely the same verdict) rather than hunted for a leak. The runner naming every unfinished test as the
culprit belongs in agent-runner, not in this repo.

## Not verified / not 1:1

- No gameplay touched, so there was nothing to check against the original.
- The s3 run itself can't be replayed. The measurements come from this worktree's build of the same binary hash
  b7d13a0dbcbee95b, so the per-test figures are from this machine, not from s3.
