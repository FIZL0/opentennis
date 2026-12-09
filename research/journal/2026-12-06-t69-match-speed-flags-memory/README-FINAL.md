# T69: `flags_carry_the_match_speed` doesn't grow; it was blamed, not guilty

The run's memory watch (2026-12-06, same event family as T48-T59, T65 and T66, see T58's journal) ended the hst-play
test binary in slot s3 at about 8 GB and listed `play::netplay::tests::flags_carry_the_match_speed`
(crates/hst-play/src/play/netplay.rs) as running. It was filed as T69.

## Findings

- Code read: the test builds a 2-seat Room and calls `flags` three times (hz 0 / default, 50, and 42, which is invalid
  and falls back to 60). It checks `Room::match_hz` (a branch plus `match_speed::valid`), serializes the Room once to
  JSON, and calls `net::delay_at` and `net::delay_for`, which are one arithmetic expression with a clamp to 2..=15.
  All of it is pure and fixed-size: no loop that can run unbounded, and no World, disc, network, or clock. Nothing to
  bound, so no code was changed.
- Measured (debug test binary built at main 2c9bbe70, peak RSS of the child via getrusage):
  - this test alone, 3 runs, and the 6 `netplay::tests::flags_*` tests together: peak 40 MB in total, each finished
    in 0.00 s.
- Conclusion: the 8 GB was the whole hst-play binary with its heavy tests overlapping while other slots built (the
  per-test peaks T58 measured). This test was only the one running when the watch fired. The fix is T123 (still open:
  a shared lock so at most one or two heavy hst-play tests run at once). No new task filed.

## Not verified / not 1:1

I did not reproduce the 8 GB of the s3 run, which ran the full binary alongside other slots' builds. I measured only
this test alone, repeated, and its `flags_*` siblings. No gameplay or test behaviour changed, so there is nothing to
check against the original.
