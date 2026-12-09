# T65: `a_watcher_who_leaves_while_loading_doesnt_hold_the_cup_match` doesn't grow; it was blamed, not guilty

The run's memory watch (2026-12-06, same event family as T48-T59, see T58's journal) ended the hst-play test
binary in slot s3 at about 8 GB and listed
`netplay::tests::a_watcher_who_leaves_while_loading_doesnt_hold_the_cup_match` as running
(crates/hst-play/src/play/netplay.rs). It was filed as T65.

## Findings

- Code read: the test builds a bare bevy World with one Netplay resource (2 seats, 2 watchers). Its only loops are
  fixed: an `age` helper that calls the watcher-ageing step secs*60 times (4 × 15 s and 1 × 1 s, 3660 steps in
  total), and a 4-pass loop of keep-alives. The ageing step only touches a per-watcher silence map and a gone set,
  keyed by the two watcher names, so neither grows past 2 entries. The intro tick step runs once. No disc, no match,
  no clock, no network socket: deterministic. Nothing to bound, so no code was changed.
- Measured (debug test binary built on this branch at main 23ac416e):
  - this test alone: peak 61 MB max RSS (getrusage of the child), finishes in under 0.01 s;
  - 6 repeated runs: all pass, each in under 0.01 s;
  - with a 1 GB virtual-memory cap (ulimit -v): passes 3 times out of 3;
  - the 18 netplay::tests outside the `matches` submodule: run together in 0.01 s.
- Conclusion: the 8 GB was the hst-play binary as a whole, with its heavy tests (netplay match tests, fifty_hz
  recordings, save_game, 500 MB-1.2 GB each, measured in T58's journal) overlapping while other slots built. This
  test was only the one running when the watch fired. The fix for that is already filed as T123 (a shared lock so
  at most one or two heavy hst-play tests run at once). No new task filed.

## Not verified / not 1:1

I did not reproduce the 8 GB of the s3 run, which ran the full binary alongside other slots' builds. I measured
only this test alone, repeated, and its module's light tests. No gameplay or test behaviour changed, so there is
nothing to check against the original.
