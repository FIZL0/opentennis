# T61 — US 60 Hz helper takes the disc turn before reading its recording

The US test helper (`us` in `crates/hst-play/src/play/fifty_hz.rs`) read `fixtures/match_s05.bin` (220 MB) and
`rng_s05.bin` (15 MB) before taking the `EU_DISC` lock, so every US test queued behind a European one held its own
copy of the recording while it waited. The lock is now taken first, as T54 did for the European helper. Missing
fixtures still skip the test (after the lock, which is cheap when no other test holds it).

Checked: `tools/check.sh -p hst-play the_us_` (both US tests) and `us_` pass.

## Not verified / not 1:1

none — test-harness change only; no gameplay code touched. Peak memory under a full parallel run wasn't measured.
