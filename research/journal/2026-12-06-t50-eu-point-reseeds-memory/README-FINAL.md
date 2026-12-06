# T50: `eu_point_reseeds` doesn't grow; it was blamed, not guilty

The merge's memory watch (2026-12-06, run.log) ended the hst-play test binary at 2.8 GB. It filed one task per test in
`play::fifty_hz::tests` that it listed as "running" (T48–T53, see T49's journal). T50 is `eu_point_reseeds`.

## Findings

- `eu_point_reseeds` is `#[ignore]`. tools/check.sh and tools/gate.sh run `cargo test` without `--ignored`, so the
  merge gate never runs it. It could not have been holding memory during the merge.
- Measured standalone (debug build, test binary `eu_point_reseeds --ignored --nocapture`, RSS sampled every 2 s from
  /proc): it passes in 2.9 s with a peak RSS of 1.0 GB (1 023 928 KB), with the full 36 000-frame RNG recording
  (eu-rng-full.bin, 271 MB) present. It prints the shared reseed offset for the points at ticks 1993, 3256, 4353 (-3)
  and 5615 (-2).
- Code read: the RNG recording is read once (271 MB), and the bot match recording (266 MB) is read once here and once
  more inside the play helper. That gives one generator state per recorded frame (36 000, ~90 MB), and the generators
  after each of the first `keep` ticks (6200 by default, `HST_M183A1_KEEP`). Play runs only `keep` ticks. The per-point
  search is a fixed 40 000 steps x 300 draws, and its 300-entry list is freed each step. Nothing grows per case or loops
  without end, so it is already bounded and no code was changed.
- The 1 GB peak is the two copies of the recordings plus the parsed generator states. That is fine for a hand-run probe.
- Where to look instead: the non-ignored fifty_hz tests running in parallel in that binary (T48, T52, T53, T54).

## Not verified / not 1:1

none. No gameplay changed; the test's behaviour and result are unchanged.
