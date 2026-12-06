# T53: the European first-serve test doesn't grow; it read the whole 266 MB recording

The merge's memory watch ended the hst-play test binary at about 3 GB and listed
`play::fifty_hz::tests::the_european_first_serve_set_up_plays_as_recorded` among the running tests. The task was to
make that test stop growing.

## Findings

- Measured standalone (debug test binary, `--exact`, peak RSS via getrusage of the child): before the change it passed
  in 0.7 s at a peak of 354 MB.
- The play loop is a fixed 450 ticks. The per-tick probe lists (SHOTS, rngs with keep 0) hold 450 small entries.
  Nothing grows without bound.
- The 354 MB came from reading `fixtures/m169/eu-bot-match.bin` whole (266 MB, ~8 KB fixed-size samples) to build the
  recorded tick table. The test uses ticks 0–438 of it.
- The whole `fifty_hz` module run together peaked at 1.9 GB (1.2 GB with one test thread). Several tests each read the
  266 MB file. `the_european_generators_play_as_recorded` alone peaks at 1.1 GB; its own task, T54, also reads the
  recording again through `frames_live`.

## Change

- New test helper `recording_from_set_up(file, ticks)` in `crates/hst-play/src/play/fifty_hz.rs`. It streams the
  recording sample by sample, skips to the first serve set-up sample, and keeps 2× the played ticks' worth of samples
  (loading stalls are samples without a tick). When the tick count is `None` (the ignored whole-match probe), it keeps
  all of it.
- `european_rngs` uses the helper, so the first-point and generators tests get it too.

## Result

- This test: 105 MB peak, 0.3 s.
- First-point test: 353 → 108 MB.
- Generators test: 1136 → 901 MB. The rest is its own reads, T54.
- `tools/check.sh -p hst-play fifty_hz` passes (5 tests). Assertions are unchanged.

## Not verified / not 1:1

none. No gameplay code changed; the test asserts the same ticks bit for bit as before.
