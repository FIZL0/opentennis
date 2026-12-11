# T161 — serve, timing and umpire tests read each disc

## What changed

- hst-sim tests `serve.rs`, `timing.rs` and `umpire.rs` no longer read the extracted US files
  (`fixtures/xb/TRAJ/...`, `fixtures/iso/SYSTEM.CNF`, `fixtures/iso/ZZBIN/GAME.BIN`). They read each disc present
  through `fixture::discs()`, using the helpers T158 added in `crates/hst-sim/tests/common/mod.rs` (`Traj`,
  `traj_discs()`, `exes()`).
- `serve.rs`:
  - `serves_launch_like_the_game` reads the serve tables (`servK`, `servK_dw1`) from each disc in `traj_discs()`.
    The European disc is skipped: its tables are re-solved for 50 Hz, and the recordings are of the 60 Hz US game.
  - `round1_turned_serves` and `rally_effects_like_the_game` read the program from each disc (`exes()`).
- `timing.rs`:
  - `timed_launches_like_the_game` and `timed_smashes_like_the_game` use each disc's own trajectory tables.
    Before, they ran on every disc but always with the US extracted tables.
  - Both skip the European disc (50 Hz tables).
  - Launches also skip the Japanese disc, through a local `JAPAN_TRAJ`, for the same reason as `shot_tables.rs`: some
    of its stroke and volley tables are its own, and there is no recording of its game. On a full run 47 of 260
    launches came out wrong with its tables. The Japanese smashes test still runs, and passes.
- `umpire.rs`: `umpire_s05` and `umpire_tiebreak` read the scoreboard timing from each disc's program (`exes()`).
  They pass on US, European and Japanese.

## How it was checked

- `HST_FULL_TESTS=1 cargo test` on `serve`, `timing` and `umpire`: all pass on US, European and Japanese where they run.
- `tools/check.sh -p hst-sim serve`, `timing` and `umpire`: pass. A normal run uses the US disc only.

## Not verified / not 1:1

- The European and Japanese disc tables for strokes and volleys (Japan), and all trajectory-table tests (Europe), are
  not checked against a recording. There is no recording of those games' launches, the same gap T158 had.
- The timing tests used to run on the European disc with US tables. That coverage is dropped: it never tested
  Europe's own data.
