# T75: `lockstep_over_a_slow_link` doesn't grow; it was blamed, not guilty

The run's memory watch (2026-12-06, same event family as T48-T59, T65, T66, T69 and T70, see T58's journal) ended the
hst-play test binary in slot s3 at about 8 GB and listed `play::netplay::tests::lockstep_over_a_slow_link`
(crates/hst-play/src/play/netplay.rs) as running. It was filed as T75.

## Findings

- Code read: the test runs two `Lockstep` machines for a fixed 2000 rounds over a simulated 6-tick link with delay 7.
  Everything it holds is bounded:
  - the in-flight message list holds at most about 2 × lag messages (each round delivers what is due and adds at most
    one per machine);
  - `pending` per machine is capped, because `heard` drops pads more than `ahead()` (2·delay + 60) ticks past the next
    one, and `advance` removes each tick it runs;
  - `log` grows one entry per tick run, at most 2000 entries of 4 pads (tens of KB).
  The hash maps aren't touched. The tail check is a 2-tick Lockstep with two advances. There is no loop that can run
  unbounded, and no World, disc, network, or clock. Nothing to bound, so no code was changed.
- Measured (debug test binary at main 9944d03c, peak RSS of the child via getrusage):
  - this test alone, 3 runs: 40 MB each, each finished in 0.00 s;
  - all `netplay::tests::lockstep*` tests together: 40 MB.
- Conclusion: the 8 GB was the whole hst-play binary with its heavy tests overlapping while other slots built (the
  per-test peaks T58 measured). This test was only the one running when the watch fired. The fix is T123 (still open:
  a shared lock so at most one or two heavy hst-play tests run at once). No new task filed.

## Not verified / not 1:1

I did not reproduce the 8 GB of the s3 run, which ran the full binary alongside other slots' builds. I measured only
this test alone, repeated, and its `lockstep*` siblings. No gameplay or test behaviour changed, so there is nothing to
check against the original.
