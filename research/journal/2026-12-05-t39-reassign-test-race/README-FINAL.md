# T39: reassign_in_a_match races the Challenge/Gauntlet flags

## Task

Make `play::main_menu::pause::tests::reassign_in_a_match` robust. It failed under
load in F90's merge gate and passed alone. Find what it races and remove that,
rather than widening a timeout.

## What was happening

The gate log (`context/notes/run.log`, 2026-12-05T18:31, F90) shows two tests failing
together and then passing alone: `reassign_in_a_match` and
`drop_in::tests::join_and_hand_back_over_the_pause`.

Neither is timing, ports or files. Both drive the controllers screen's drop-in presses
(`Menu::drop_in_open` in `crates/hst/src/play/main_menu/drop_in.rs`), which asked
`hst-play`'s `match_stats::next::drop_in_open`. That reads process-wide match-mode
flags (Challenge, Daily challenge, Challenge team-up, Gauntlet run). They are atomics
set by `set_challenge` / `set_daily` / `set_team_challenge` / `set_run`.

Other tests in the same `hst` test binary start Challenges, Daily challenges and
Gauntlet runs through the menu, which set those flags. While one was set, the drop-in
seats read as closed (fixed line-up), so △ on a computer seat did nothing and the
assertion failed.

## What changed

- `crates/hst/src/play/main_menu/drop_in.rs`: `Menu::drop_in_open` now goes through a
  small `lineup_open(n)`. The real build still calls
  `match_stats::next::drop_in_open(n, false)`. Under `cfg(test)` it uses the plain
  local-match rule, `match_stats::next::open_seats(n, false, false)`.
- `crates/hst-play/src/play/match_stats/next.rs`: `open_seats` made `pub` so the hst
  test can call it.

No timeout was touched. Game behaviour is unchanged.

## Proof

- With `set_challenge(true)` and `set_run(true)` forced at the start of
  `reassign_in_a_match`, the old code fails (`pause.rs:753`, left `([], true)`,
  right `([Sound(2)], false)`). The fixed code passes.
- `tools/check.sh -p hst main_menu`: 704 tests passed.

## Not verified / not 1:1

None: test-only change, no gameplay behaviour involved.

Note: hst's menu tests no longer exercise the Challenge/Gauntlet line-up through the
controllers screen. That rule is covered by `hst-play`'s `open_seats` test.
