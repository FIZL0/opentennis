# T74: `intro_skip_reaches_both` doesn't grow; it was blamed, not guilty

The run's memory watch (2026-12-06, same event family as T48-T59, T65-T70, see T58's journal) ended the hst-play
test binary in slot s3 at about 8 GB and listed `play::netplay::tests::intro_skip_reaches_both`
(crates/hst-play/src/play/netplay.rs) as running. It was filed as T74.

## Findings

- Code read: the test builds two Worlds (host and guest), each with a Netplay for a 2-seat room with delay 4, starts
  the court intro, and runs a fixed 40 rounds. Each round delivers the messages that are due from a simulated wire
  (3-tick latency), then each machine does one intro tick (the guest presses ✕ on its tick 10) and puts its outgoing
  messages on the wire. Messages are added at most one or two per machine per round and removed when delivered, so
  the wire holds a handful of messages at most. `intro_tick` does one lockstep advance and pushes one message; no loop
  in it or in `hear` can run unbounded. No disc, mods folder, real network or clock. Nothing to bound, so no code was
  changed.
- Measured (debug test binary at main 9944d03c, peak RSS via getrusage of the child):
  - this test alone: 43 MB over 3 runs, each finished in 0.00 s;
  - all `netplay::tests::intro*` tests together: 42 MB, 0.00 s.
- Conclusion: the 8 GB was the whole hst-play binary with its heavy tests overlapping while other slots built (the
  per-test peaks T58 measured). This test was only the one running when the watch fired. The fix is T123 (still
  open: a shared lock so at most one or two heavy hst-play tests run at once). No new task filed.

## Not verified / not 1:1

I did not reproduce the 8 GB of the s3 run, which ran the full binary alongside other slots' builds. I measured only
this test alone, repeated, and its `intro*` siblings. No gameplay or test behaviour changed, so there is nothing to
check against the original.
