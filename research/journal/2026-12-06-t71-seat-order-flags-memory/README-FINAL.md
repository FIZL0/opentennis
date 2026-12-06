# T71: `flags_put_each_seat_in_match_order` doesn't grow; it was blamed, not guilty

The run's memory watch (2026-12-06, same event family as T48-T59, T63, T65, T66 and T69, see T58's journal) ended the
hst-play test binary in slot s3 at about 8 GB and listed `play::netplay::tests::flags_put_each_seat_in_match_order`
(crates/hst-play/src/play/netplay.rs) as running. It was filed as T71.

## Findings

- Code read: the test builds a 4-seat doubles Room and calls `flags` twice: once as guest "g" with two local devices,
  and once as "host" with the swap-hands toggle on. `flags` maps over the Room's 4 seats and the fixed match order
  (`[0, 2, 1, 3]` for doubles, `[0, 1]` for singles), joins the short strings, and calls `Seat::flag` (hst-base
  seats.rs, a map over the seats), `FirstServer::flag`, `match_speed::flags` (hst-base, at most two strings) and
  `Handicaps::flag` (a map over 4 levels). The device iterator is consumed once and never cycles. Everything is pure
  and fixed-size: no loop that can run unbounded, and no World, disc, network or clock. Nothing to bound, so no code
  was changed.
- Measured (debug test binary built at main 43d51f18, peak RSS of the child via getrusage):
  - this test alone, 3 runs: peak 41 MB each, each finished in 0.00 s;
  - all 6 `netplay::tests::flags_*` tests together: peak 41 MB.
- Conclusion: the 8 GB was the whole hst-play binary with its heavy tests overlapping while other slots built (the
  per-test peaks T58 measured). This test was only the one running when the watch fired. The fix is T123 (still open:
  a shared lock so at most one or two heavy hst-play tests run at once). No new task filed.

## Not verified / not 1:1

I did not reproduce the 8 GB of the s3 run, which ran the full binary alongside other slots' builds. I measured only
this test alone, repeated, and its `flags_*` siblings. No gameplay or test behaviour changed, so there is nothing to
check against the original.
