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
  `match_stats::next::drop_in_open(n, false)`. Under `cfg(test)` it reads a
  thread-local match mode `(fixed, run)`, set per test with `set_test_lineup(fixed, run)`
  (default: plain local match), and passes it to the shipped rule
  `match_stats::next::open_seats`. Rust's test harness runs each test on its own
  thread, so a test that starts a Challenge or Gauntlet elsewhere can't change another
  test's line-up. The process-wide flags in `hst-play` stay, because the real game reads
  them from Bevy systems on other threads.
- `crates/hst-play/src/play/match_stats/next.rs`: `open_seats` made `pub` so the hst
  test can call it.

The first version of this fix skipped the real rule in tests. A spec review on
2026-12-06 flagged that, and this version fixes it: the tests now run the shipped
`open_seats` rule with the line-up they set.

No timeout was touched. Game behaviour is unchanged.

## Proof

- New test `drop_in::tests::fixed_and_gauntlet_lineups_over_the_pause`: a Challenge-style
  fixed line-up opens no seat on the paused controllers screen, and a Gauntlet run opens
  only the doubles partner (seat 2P). This brings back hst-side coverage of those
  line-ups.
- Rebased onto main on 2026-12-06, which also added a Challenge team-up flag to the same
  fixed check. After the rebase: `tools/check.sh -p hst main_menu` 811 passed;
  `-p hst drop_in` passed; `reassign_in_a_match` passed.
- Earlier, with `set_challenge(true)` and `set_run(true)` forced at the start of
  `reassign_in_a_match`, the old code failed (`pause.rs:753`, left `([], true)`,
  right `([Sound(2)], false)`). That is the race this task removes.

## Not verified / not 1:1

None: test-only change, no gameplay behaviour involved.
