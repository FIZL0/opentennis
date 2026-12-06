# T73: `host_only_words_come_from_the_host` doesn't grow; it was blamed, not guilty

The run's memory watch (2026-12-06, same event family as T48-T59, T65-T70, see T58's journal) ended the hst-play
test binary in slot s3 at about 8 GB and listed `play::netplay::tests::host_only_words_come_from_the_host`
(crates/hst-play/src/play/netplay.rs) as running. It was filed as T73.

## Findings

- Code read: the test builds a 4-seat doubles Room (host, g, g2, g; delay 4) and two Worlds that hold only a Netplay
  resource (no Game, disc, network, clock or mods). On the guest it feeds one forged State and Lobby from "g2", which
  the host-only check drops before anything is stored, then the same two from "host", which are stored. On the host
  it feeds a forged Rejoined from "g" (dropped), then one from "host", which clears the away list. Six messages in
  total, each handled once. `Netplay::new` walks the 4 seats; the lockstep fills only the delay's idle ticks; the
  state from the host is 8 bytes, and resync pieces are capped at STATE_MAX anyway. There is no loop that can run
  unbounded. Nothing to bound, so no code was changed.
- Measured (debug test binary at main 9944d03c, peak RSS via getrusage of the child):
  - this test alone: 42 MB over 3 runs, each finished in 0.00 s;
  - all 18 `netplay::tests` outside the `matches` module together: 78 MB, 0.01 s.
- Conclusion: the 8 GB was the whole hst-play binary with its heavy tests overlapping while other slots built (the
  per-test peaks T58 measured). This test was only the one running when the watch fired. The fix is T123 (still
  open: a shared lock so at most one or two heavy hst-play tests run at once). No new task filed.

## Not verified / not 1:1

I did not reproduce the 8 GB of the s3 run, which ran the full binary alongside other slots' builds. I measured only
this test alone, repeated, and its netplay siblings outside `matches`. No gameplay or test behaviour changed, so there
is nothing to check against the original.
