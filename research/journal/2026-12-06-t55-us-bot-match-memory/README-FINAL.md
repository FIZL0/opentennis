# T55: `the_us_bot_match_plays_as_recorded` doesn't grow; it was blamed, not guilty

The merge's memory watch (2026-12-06, same event as T48-T54, see T49's journal) ended the hst-play test binary at
about 2.8-3 GB and listed `play::fifty_hz::tests::the_us_bot_match_plays_as_recorded` as running. This is the
US counterpart of T51's European test. It was filed as T55.

## Findings

- The test is `#[ignore]`. tools/check.sh and tools/gate.sh run `cargo test` without `--ignored`, so the gate never
  runs it. The runner's attribution lists every test in the module, ignored ones included.
- Measured standalone (debug build, run from crates/hst-play:
  `hst_play-… play::fifty_hz::tests::the_us_bot_match_plays_as_recorded --ignored --exact`, VmHWM sampled each
  second): passes in 5.6 s, peak RSS 492 MB.
- Code read: what the test holds is fixed by its inputs, not by a loop. It reads the 220 MB slot-5 match recording
  (fixtures/match_s05.bin) once and keeps its recorded ticks. It keeps one tick tuple per played tick (recording
  length + 10, about 7 400), and the generators for the first `keep` ticks (6 815 at most, about 10 KB each, ~70 MB).
  The generator recordings (52 MB and 20 MB) and their parsed states are loaded once. The seed search loop
  (`while r.0 != setup`) walks a fixed rand() state with no allocation. The side searches are capped (2 000 000 /
  400 / 3 000 steps) and allocate nothing per step. No Vec grows without a bound, so no change was made.
- The whole fifty_hz module as the gate runs it (5 non-ignored tests in parallel): 1.9 GB peak, 2.6 s, all pass.
  So the 2.8 GB fits the whole hst-play binary (about 400 tests, several fifty_hz and match tests each holding a few
  hundred MB of recordings at once), not a leak in this test.
- Possible lever if the merge's memory stays tight (not done here, not asked): run the recording-heavy fifty_hz tests
  one at a time (a shared lock like the existing EU_DISC lock already serialises some of them), or adjust the
  runner's min free memory handling.

## Not verified / not 1:1

none. No gameplay or test behaviour changed.
