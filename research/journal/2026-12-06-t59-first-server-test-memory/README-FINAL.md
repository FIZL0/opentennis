# T59: `offbeat_first_server_reaches_the_match` doesn't grow; it was blamed, not guilty

At 2026-12-06 17:33 the runner's memory watch (same event as T48-T58, see T55's journal) ended the merge worktree's
hst-play test binary, the run's biggest process at 2.8 GB, with 3.4 GB free under the 4 GB min_free_mem_gb. It listed
all 12 tests running in that binary as suspects: nine `play::fifty_hz` tests and the three `play::first_server` tests.
It filed this one as T59.

## Findings

- Measured on its own (debug build, run from crates/hst-play:
  `hst_play-… play::first_server::tests::offbeat_first_server_reaches_the_match --exact`, peak RSS from wait4): passes
  in 2.5 s at a 141 MB peak.
- Code read: the test builds two minimal Bevy apps for a doubles match (one with 3P serving first, one plain) and steps
  the first at most 12 000 fixed ticks. It stops as soon as it has seen two servers. Each step pushes one idle pad frame
  into the replay queue, and the input system pops it in the same tick, so the queue never grows. The `servers` list
  holds at most 2 entries. The systems it runs (input, control, simulate, motions, character tick, played_out,
  held_ball) spawn no entities and send no messages. The match's sound/voice cue lists (sounds, cheers, lines) are
  drained by sound systems the test doesn't run, so they do pile up here, but only a few small entries per point over
  at most 12 000 ticks (counted in the 141 MB). Nothing grows without a bound, so no code was changed.
- So the 2.8 GB is the whole binary's total: about 400 tests running in parallel, several fifty_hz tests each holding
  hundreds of MB of recordings (T50, T51, T55 measured 0.4-1.0 GB each). It is not a leak in this test.
- Lever if merges stay tight on memory (not done, not asked): see T55's note (run the recording-heavy fifty_hz tests
  one at a time, or have the runner's memory watch name the test that actually grew instead of every test running).

## Not verified / not 1:1

none. No gameplay or test behaviour changed.
