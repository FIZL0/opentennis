# T128 — four_peers_on_a_bad_network independent of wall time

`play::netplay::tests::matches::four_peers_on_a_bad_network` failed about 2 in 13 full hst-play runs. An earlier note
(F11's journal) saw a ggrs input queue assertion under load. The test always passed when run alone.

## Problem

- The test failed about 2 in 13 full hst-play runs and passed every time it ran alone.
- The failing assert itself was not reproduced here: before the fix, 5 runs of the test alone under CPU load (2 busy
  loops on its core) all passed. The only recorded failure message is F11's ggrs input-queue assertion (ggrs' own
  `assert!`s in its input queue, which panic when the peers' frames and inputs get out of the order ggrs expects);
  real-time pacing was the one load-dependent input to the harness, so the fix removes the cause rather than loosening
  an assert.

## Cause

- Its harness `lossy` (`crates/hst-play/src/play/netplay.rs`, shared with `two_peers_on_a_bad_network` and
  `a_one_way_outage`) ran ggrs on real time. Rounds with a tick ran as fast as they could; rounds without one slept
  to 16.7 ms.
- ggrs' pings, resends, keep-alive, time sync (`frames_ahead`) and our own resend ("moved") all read ggrs' clock. So
  how long a round really took under load changed what the peers saw.
- The vendored ggrs already has a thread-drivable clock (`ggrs::clock`, B494), used by `play_rollback_at`, but `lossy`
  never drove it.

## Fix

- `lossy` calls `ggrs::clock::drive(true)` before the sessions are built. They stamp their stats start time when built,
  and driving the clock later made `network_stats` underflow ("attempt to subtract with overflow" in `protocol.rs`).
- It advances the clock 16.667 ms at the start of every round, drops the sleep, and calls `drive(false)` at the end.
- A round is now exactly a 60th of a second to ggrs, whatever it costs in real time.
- Timing differs slightly from before: rounds in which a peer ticked used to take only their real cost (under 16.7 ms)
  to ggrs, now every round is 16.667 ms, as in `play_rollback_at`; the test's asserts are unchanged.

## Results

- The `on_a_bad_network` tests and `a_one_way_outage` pass.
- Soak: 40 runs of `four_peers_on_a_bad_network`, 4 at a time pinned to 4 cores: 40/40 pass. The longest wait was 1
  round for every peer. Before, some peers waited 8–11 rounds, also under load with 2 busy loops on one core.
- Each run takes about 9–10 s and no longer sleeps.
- Full `HST_NETPLAY=1 tools/check.sh -p hst-play` after the fix: 386 tests pass (3 min); again with
  `RUST_TEST_THREADS=1`: 386 pass (5.5 min).

## Note

- Results still differ slightly from run to run (ticks 561–588, held/re-run counts, biggest datagram 388–466 bytes),
  alone and under load alike. This is not wall time. ggrs keeps its remote peers in a HashMap, so the send order
  differs per run, and that order decides which datagrams the shared loss generator drops. ggrs' random sync handshake
  numbers add to it.
- The asserts have wide margins against this (worst wait 1 vs limit 60).

## Not verified / not 1:1

- The original failing assert was never reproduced (see Problem), so the fix is shown by the cause removed and by 40/40
  soak runs plus two full-suite runs, not by a before/after of the failure. Otherwise a test-harness change only,
  nothing to check against the original game.
