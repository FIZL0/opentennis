# T157 — oracle tests on known-good hashes

- `crates/hst-oracle/src/known.rs`: `Known` (per test: `check(port, || game, || case)`, `record`, `differ`, `finish`),
  64-bit FNV-1a over the Debug of each port result; `F`/`bits` compare f32 by bits. Hashes in
  `crates/hst-oracle/tests/known/<test>[-<disc>].hash` (one file per test, so parallel tests never race).
- Normal run: port only, hash vs stored. `HST_FULL_TESTS=1`: oracle compare. `HST_UPDATE_HASHES=1`: full compare,
  then store on pass.
- All 12 oracle test files converted; inputs and seeds unchanged. Oracle-only checks (IEEE-truncation count in
  `lookup_frames`, world-sweep hits in walker, RAM table checks in serve_ik, partial-replay-flag assert) run in full
  mode only; their hashed counterparts cover fast mode.
- The Japanese aim's nudge coins come from the game's RNG: the hash uses coins from the case number; the full run
  also compares with the game's coins.
- `HST_UPDATE_HASHES=1 tools/check.sh -p hst-oracle` passed (33 tests, 55 hashes stored); then the normal run passed against them: per test binary at most 1.41 s (was up to 6.74 s; user time 7 s vs 67 s).
- `tools/release.sh` exports `HST_FULL_TESTS=1` and runs `tools/check.sh -p hst-oracle -p hst-sim` before commits/builds.
- hst-sim's slow recording comparisons: not done, filed as T157a (context budget).

## Not verified / not 1:1

- hst-sim recording tests still compare against recordings on every run (T157a).
- tools/check.sh unchanged (env passes through; editing it would force the whole gate).
