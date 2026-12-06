# T76: `a_bot_takes_a_silent_peers_seat` doesn't grow; it was blamed, not guilty

The run's memory watch (2026-12-06, same event family as T48-T59, T65, T66 and T69, see T58's journal) ended the
hst-play test binary in slot s3 at about 8 GB and listed `play::netplay::tests::matches::a_bot_takes_a_silent_peers_seat`
(crates/hst-play/src/play/netplay.rs) as running. It was filed as T76.

## Findings

- Code read: the test runs three peer Apps (host, h, g) through the `peers` helper for a fixed number of rounds: kill
  (600) + (recover::SILENT 3 s + recover::WAIT 20 s under cfg(test)) * 60 + 1200 = 3180 rounds. The in-flight message
  list `wire` is drained every round and only holds messages due within 3 rounds; messages to the killed peer are
  dropped. `said` and `asked` get two pushes each. `in_step` only reads the logs. The only per-round growth is the
  lockstep pad log, a few bytes per tick. No loop can run unbounded, so no code was changed.
- Measured (debug test binary at main 9944d03c, run alone from crates/hst-play, VmHWM sampled every 0.5 s):
  - 3 runs peaked at 533, 527 and 523 MB, each finishing in about 6.3 s. RSS climbs while the three Apps load the disc
    and start the match, then levels off.
- Growth check: a temporary local change lengthened the run by 6000 rounds (9180 rounds, about 3x). Peak 537 MB, flat
  at 534-537 MB for the last ~15 s of a 23 s run. So memory does not scale with rounds. The change was reverted.
- Matches T58's measurement of the netplay match tests at 535-590 MB each.
- Conclusion: the 8 GB was the whole hst-play binary with its heavy tests overlapping while other slots built. This
  test was only the one running when the watch fired. The fix is T123 (still open: a shared lock so at most one or two
  heavy hst-play tests run at once). No new task filed.

## Not verified / not 1:1

I did not reproduce the 8 GB of the s3 run, which ran the full binary alongside other slots' builds. I measured only
this test alone, at normal and 3x length. No gameplay or test behaviour changed, so there is nothing to check against
the original.
