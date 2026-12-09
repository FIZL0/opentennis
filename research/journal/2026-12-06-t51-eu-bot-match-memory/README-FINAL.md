# T51: `the_european_bot_match_plays_as_recorded` doesn't grow; it was blamed, not guilty

Same event as T49. The merge's memory watch (2026-12-06, F93's merge; see T49's journal) ended the hst-play test
binary at about 2.8 GB and filed one task per test in `play::fifty_hz::tests`, this one as T51.

## Findings

- The test is `#[ignore]`. tools/check.sh and tools/gate.sh run `cargo test` without `--ignored`, so the merge gate
  never runs it. It could not have been holding memory during the merge.
- Measured standalone (debug build, `hst_play-… --exact --ignored --nocapture
  play::fifty_hz::tests::the_european_bot_match_plays_as_recorded`, RSS sampled every 5 s): it passes in 13.7 s with a
  peak RSS of 368 MB. Most of that is the 266 MB recording (fixtures/m169/eu-bot-match.bin), read once. The parsed
  frames borrow it, so there is no copy.
- Code read: the recording expands to 31 113 ticks. A script that read each sample's phase and tick counter found no
  counter jump over 50 ticks, so the per-sample repeat in the tick expansion cannot blow up.
- The played match runs a fixed recorded length + 10 ticks. The per-tick lists are all bounded by that tick count, a few
  MB at most: the played ticks, the shot probe's per-tick list, the kept generators (only for the first `keep` ticks,
  which is 0 here), and the flight probe (only when its env var is set). No walk loops.
- It is already bounded, so no code was changed.
- Where to look instead: one of the non-ignored fifty_hz tests running in parallel (T48, T52, T53, T54), as T49 also
  says.

## Not verified / not 1:1

none. No code or gameplay changed; the test's behaviour and result are unchanged.
