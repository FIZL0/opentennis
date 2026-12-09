# T52: `the_european_first_point_ends_as_recorded` was bounded; the European tests held the recording while they waited their turn

The merge's memory watch (2026-12-06, run.log) ended the hst-play test binary at ~2.8 GB and filed one task per
fifty_hz test (T48–T53). As T49 found, it blames every test in the module, not the one that grew.

## Findings

- Standalone (debug test binary, `HST_REQUIRE_DISC=1`, peak RSS via getrusage): this test passes in 0.4–0.6 s and
  peaks at 355 MB. It plays a fixed 600 ticks; nothing grows per tick past that.
- The 355 MB is almost all the 266 MB recording `fixtures/m169/eu-bot-match.bin`, read whole.
- Per-test peaks before the change: a_bot_match_at_50_hz 95 MB, first_point 355 MB, first_serve_set_up 356 MB,
  generators 1139 MB, us_first_serve_set_up 343 MB. The whole fifty_hz module (RUST_TEST_THREADS=8) peaked at 1904 MB.
- Cause of the overlap: the shared helper `european_rngs` read the 266 MB recording before taking the EU_DISC lock and
  kept it alive while the whole match played. So every European test queued on the lock held its own copy at once.

## Change

- `crates/hst-play/src/play/fifty_hz.rs`, `european_rngs`: check the file exists, take the lock, then read it and turn
  it into ticks straight away. The raw bytes are dropped before the match plays. Test results are unchanged.
- After: this test peaks at 297 MB; the module at 1376 MB (8 threads).
- What's left is mostly `the_european_generators_play_as_recorded` (1.1 GB alone). It reads the recording plus the rng
  recordings before the lock too. That's T54's to bound, left alone here to keep merges clean.

## Not verified / not 1:1

none. Test-only change, no gameplay touched; the test's assertions and results are unchanged.
