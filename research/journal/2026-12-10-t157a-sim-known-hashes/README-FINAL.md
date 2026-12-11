# T157a — faster hst-sim disc tests: US disc only on normal runs, unpacked archives shared per test file

Task: give hst-sim's slow port-vs-recording tests the hst-oracle known-good-hash scheme from T157
(`crates/hst-oracle/src/known.rs`: normal run hashes the port's results, full comparison only under
`HST_FULL_TESTS=1`), to make `tools/check.sh -p hst-sim` faster.

## Timing (2026-12-10)

Debug test profile, with hst-sim and hst-data at opt-level 3. Each test run alone with `--exact`. The machine is
shared with other slots, so the numbers are noisy. Sum of all hst-sim tests ≈ 65 s run one at a time. A cold page
cache made the first pass much slower than the second.

Slowest tests on the warm pass:

- `player::pelvis_table_from_disc` 5.8 s
- `line_calls::live_ball_comes_to_rest_as_the_game` 4.1 s
- `swing::recorded_dives` 3.9 s
- `platforms::same_state_hash_on_x86_64_aarch64_wasm32` 3.3 s (already a hash test; cross-builds)
- `motion::nodes_ram` 2.5 s
- `timing::timed_launches_like_the_game` 2.2 s
- `motion::clip_sampler_ram` 1.9 s
- `live::live_ball_frames_match_the_game` 1.8 s
- `motion::arm_table_ram` 1.1 s

Run alone with a warm cache, `arm_table_ram` took 1.08 s and `live_ball_frames` 0.36 s. Much of the spread is
contention and disc reads.

## Finding

Unlike hst-oracle, no hst-sim test runs an emulator: hst-sim's dev-dependencies are only hst-sim and hst-data. In
hst-oracle the "original" side is the function oracle, which emulates the game's code; that is the expensive part
the hash skips. Here it is not there.

In every slow test, the recording or RAM image is the port's own input:

- each step is loaded from the recorded frame (live ball, dives, launches, rests), or
- the RAM image picks which character, costume or player the port computes for (arm tables, clip sampler, pelvis rows).

The comparison itself is a bit-equality check on values the port already produced.

Measured split:

- `live_ball_frames_match_the_game`: reading and parsing the recording 36–65 ms; building the court world from the
  disc 11–15 ms; stepping and comparing 101–118 ms per disc.
- `arm_table_ram`: RAM image read about 8 ms each; about 16 ms per player's arm table from the disc (the port);
  comparison negligible.

A normal run under the hash scheme would still have to read the recording and run the port, so it saves nothing.
It would only weaken the tests (a hash instead of a per-value diff message).

The real cost is disc parsing: the same XB archives are parsed again per test and per disc. Most disc tests run on
all three discs present (US, EU, JP). The other cost is the volume of recorded frames.

## Options for the person to choose (none promised)

- Cache parsed disc archives, skeletons and clips per test binary (a shared `OnceLock` helper in the test files).
- Run the EU/JP disc passes only under `HST_FULL_TESTS=1`.
- Do nothing: about 30 s per hst-sim run is acceptable.

## What the person chose, and what landed (2026-12-10)

The person dropped stored hashes and asked instead for two things: each disc unpacked once per test file and shared
across that file's tests, and the European and Japanese discs tested only under `HST_FULL_TESTS=1` (full runs,
`release.sh`). Normal runs test the US disc only.

What landed:

- New test helper module `crates/hst-sim/tests/discs/mod.rs`:
  - `discs::present()` is `fixture::discs()` kept to the US disc unless `HST_FULL_TESTS=1`. It prints which discs it
    left out.
  - `discs::unpacked()` gives those discs, each with a per-test-binary cache of archives unpacked (every entry
    decompressed) on first ask.
  - `Unpacked::file(archive, pick)` returns one entry. An entry that fails to decompress only errors when picked.
- Every hst-sim test file that looped over `fixture::discs()` now loops over `discs::present()`, `common/mod.rs` too.
- The cache is used where character archives (`PC/PCccCnn.XB`, `PCANI/PCccANI.XB`) are re-read most: `motion.rs`
  (`ram_clip` and `ram_arm_table` helpers and the tests that call them: `clip_sampler_ram`, `arm_table_ram`,
  `contact_solve_anim`, `fade_mix_ram`, `nodes_ram`; also `match_reaction_root`, `drawn_sampler_close`), and
  `player.rs` (`pelvis_table_from_disc`, `lefty_s04`). Other files' tests still open the disc themselves, with
  unchanged checks. They weren't converted because unpacking a whole disc's character archives costs about 0.24 s
  (below), so moving ~35 files that other tasks also edit would save little. A file whose tests re-read the same
  archives can switch to `discs::unpacked()` when it's next touched.
- The biggest single cost was in hst-sim's own unit tests: the European 60 Hz table regeneration tests in
  `crates/hst-sim/src/shot/powered/regen/tests.rs` (`a_european_archive_reads_back_at_60_hz` 16.5 s alone,
  `european_tables_at_60_hz_come_close_to_the_us_ones` 3.3 s, `cache_hit_equals_fresh_rebuild` 2.6 s). Their `europe()`
  helper now returns None (skips, saying so) unless `HST_FULL_TESTS=1`. This file is outside the task's listed files
  (`tests/**`) but it is the European-disc gating the person asked for.
- Measured: unpacking every character archive of one disc (14 characters' PCANI + PC C00) takes about 0.24 s (read
  0.007 s, decompress 0.2 s, ani/mdl parse 0.03 s), so the cache's share is small. The US-only gate is most of the win.

Timings, `tools/check.sh -p hst-sim`, tests only (build done), shared machine, load ~20–25:

- before: ≈ 60 s wall, 98 s user CPU
- after: 17–24 s wall (one outlier at 53 s under load), ~21 s user CPU
- `HST_FULL_TESTS=1`: all 352 tests pass, ≈ 62 s
- normal run: 352 pass
- whole motion test binary: 0.6 s US only vs 1.3 s all discs; player: 1.1 s vs 3.0 s

## Not verified / not 1:1

None: no port or game behaviour changed; every test checks the same values as before, on fewer discs in a normal run.
Timings are noisy (shared machine).

## State

Done (2026-12-10).
