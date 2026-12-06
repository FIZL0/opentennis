# T48 — the 50 Hz bot match test does not grow

## Problem

On 2026-12-06 at 17:33 the merge's memory guard ended the hst_play test process: 2.8 GB in use, 3.4 GB of RAM free, under `min_free_mem_gb` 4 GB. The runner filed T48 for `play::fifty_hz::tests::a_bot_match_at_50_hz_plays_the_european_program`.

## Finding: no growth in the test

Measured on this branch (HEAD = main 0a57d973), the test binary run alone with `--exact` and `HST_REQUIRE_DISC=1`:

- It passes in about 1.1–1.8 s. Peak RSS is 92 MB (getrusage `ru_maxrss`).
- It plays 7,500 fixed ticks (150 s of match at 50 Hz).
- Its only list that grows, `change_ends`, gets one entry per change of ends.

Nothing in the test grows without bound, so there was nothing to bound. No code changed.

## Why the guard named it

The gate runs every hst_play test in one process, many at once. When the guard killed that process, the runner listed 12 tests as "the test it was running": every fifty_hz test plus three first_server tests, filed as T48–T59. That list includes `eu_match_seed_search` and `eu_point_reseeds`, which are `#[ignore]` and never run in the gate. The runner blamed every test that had not reported yet, not the one using the memory. The 2.8 GB was the whole process.

## Per-test peaks (run alone, same method)

For T49–T56:

| Test | Peak RSS | Result here |
| --- | --- | --- |
| the_european_first_point_ends_as_recorded | 351 MB | passes |
| the_european_first_serve_set_up_plays_as_recorded | 352 MB | passes |
| the_european_generators_play_as_recorded | 1,134 MB | passes (largest; T54) |
| the_us_first_serve_set_up_plays_as_recorded | 264 MB | FAILS: panic at fifty_hz.rs:306, an unwrap in match_setup opening the disc (T56) |

The whole `play::fifty_hz` filter run at once peaks at 1,885 MB in 2.8 s.

## Change

None. The test stays as it is.

## Not verified / not 1:1

1. I did not reproduce the 3 GB in the full gate run (all crates' tests at once). Only per-test and per-module peaks were measured.
