# T158 — disc tests read each disc

## What changed

- hst-sim tests `tornado.rs`, `foot.rs`, `bounce_debris.rs`, `path_record.rs` and `shot_tables.rs` no longer read the
  extracted US files (`fixtures/iso/SYSTEM.CNF`, `fixtures/iso/ZZBIN/GAME.BIN`, `fixtures/xb/TRAJ/...`). They read each
  disc present through `fixture::discs()` and replay their recordings against each disc's data. A recording that is
  missing still skips.
- New `crates/hst-sim/tests/common/mod.rs`, shared by those tests:
  - `exes()` / `exes_except()`: each disc's `SYSTEM.CNF` and program.
  - `Traj`: a disc's trajectory archives, each read once.
  - `traj_discs()`.
- Skipped discs, each with a printed reason:
  - European disc: every trajectory-table test. Its tables are re-solved for 50 Hz; the recordings are of the 60 Hz game.
  - Japanese disc: the stroke, volley and lob table tests (some of its stroke and volley tables are its own), and
    `rally_spins_like_the_game` (its shot blends are its own). There is no recording of its game.
  - Smash tests, `rally_aims`, tornado, foot, debris and path record pass on all three discs.
- `crates/hst-sim/tests/ai_rally.rs`: the 16 tests that use the AI table now run once per disc (US and European; Japanese
  skipped as before, since its AI tuning differs). This is done with a `per_disc` wrapper and a thread-local table, so
  the test bodies are unchanged. Before, T156 asserted that the US and European `AIParam.csv` were identical and ran once.
- `crates/hst-data/src/exe.rs` doc comments (lines 9 and 177) now name `tests/tables.rs` instead of the removed
  `tests/releases.rs`.
- `crates/hst/src/play/main_menu/tests/release_setup.rs`: the European disc's 60 Hz table rebuild was the cost (8–24 s
  per test in a debug build; US and Japan setups take under 1 s). The test now keeps the rebuilt tables where the game
  keeps them beside that disc (`fixtures/discs/cache/traj60`, via `hst_sim::shot::regen::cache_in`). Both tests finish
  in 1.45 s once the tables are kept (they were about 23 s together).

## How it was checked

- `HST_REQUIRE_DISC=1 cargo test` on each converted file with `--nocapture`, showing each disc's run (`on SCUS-97610 …`,
  `on SCES-54535 …`, `on SCPS-15113 …`) or its skip line.
- `tools/check.sh -p hst-sim`: 352 tests passed.
- `tools/check.sh -p hst-data`: passed.
- `release_setup` timed before and after: about 23 s together before, 1.45 s after.

## Not verified / not 1:1

- The first run of `release_setup` after any change to the 60 Hz rebuild's sources (the solver hash changes) rebuilds
  the European tables once: about 16 s for that run, then about 1.5 s. Old kept files for earlier solver hashes stay in
  the cache folder, as they do in the game.
- There are no recordings of the European or Japanese game for these tests, so the skips above check nothing on those
  discs. The European 50 Hz tables, and the Japanese stroke/volley tables and shot blends, are not checked against any
  recording.
- `serve.rs`, `timing.rs` and `umpire.rs` in hst-sim still read the extracted US files. They are not in this task's
  list and are filed as T161.
