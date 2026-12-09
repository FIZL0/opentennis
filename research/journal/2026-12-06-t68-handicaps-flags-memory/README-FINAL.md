# T68: `flags_carry_the_handicaps` doesn't grow; it was blamed, not guilty

The run's memory watch (2026-12-06, same event family as T48-T59, T65, and T66; see T58's journal) ended the hst-play
test binary in slot s3 at about 8 GB and listed `play::netplay::tests::flags_carry_the_handicaps`
(crates/hst-play/src/play/netplay.rs) as running. It was filed as T68.

## Findings

- Code read: the test builds a 4-seat doubles Room and calls `flags` three times (no handicaps for "g"; then with seat 1
  at handicap 1 and seat 2 at handicap 2, for "g" and "host"). `flags` is a pure function. It iterates the room's seats
  (4) and the fixed match-slot order [0,2,1,3], pushes about 20 strings, and calls small fixed helpers: Seat::flag, the
  FirstServer flag, match_speed::flags, and Handicaps::flag. Handicaps::flag maps the four levels to a comma-joined
  string only if any level is above 0. There is no loop that can run unbounded, and no World, disc, network, or clock.
  Nothing to bound, so no code was changed.
- Measured (debug test binary on branch task/T68 at main 2c9bbe70, peak RSS via getrusage of the child):
  - this test alone: 56 MB, 3 runs, each finished in 0.00 s;
  - the 6 `netplay::tests::flags_*` tests together: 57 MB, 0.00 s.
- Conclusion: the 8 GB was the whole hst-play binary with its heavy tests overlapping while other slots built (the
  per-test peaks T58 measured). This test was only the one running when the watch fired. The fix is T123 (still
  open: a shared lock so at most one or two heavy hst-play tests run at once). No new task filed.

## Not verified / not 1:1

I did not reproduce the 8 GB of the s3 run, which ran the full binary alongside other slots' builds. I measured only
this test alone, repeated, and its `flags_*` siblings. No gameplay or test behaviour changed, so there is nothing to
check against the original.
