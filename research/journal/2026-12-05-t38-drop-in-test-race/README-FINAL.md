# T38: drop-in test race

Test `play::main_menu::drop_in::tests::join_and_hand_back_over_the_pause` failed under load in F90's merge gate and
passed when run alone. The fix removes the race instead of widening a timeout.

## What raced

The test has no wall clock, ports or files. It raced process-wide flags. `Menu::drop_in_open`
(`crates/hst/src/play/main_menu/drop_in.rs`) called hst-play's `match_stats::next::drop_in_open`, which reads the
global CHALLENGE, DAILY, TEAM and RUN statics, and the HST_RESULT_RUN env var through `run()`.

Other hst tests run on other threads in the same process. Challenge, Daily challenge, Gauntlet and team-up matches
launched through the menu set those flags (`challenge_flags`, `daily_flags`, `gauntlet_flags`, `online/team.rs`). If one
of them ran at the wrong moment, the seats were closed and the ✕ join assert failed. That only happens when tests run
alongside each other, which is why the test passed alone.

## Fix

The menu now works out its paused match's line-up from its own state, using the same expressions its launch uses to
set those flags:

- Challenge: `challenge.setup.is_some() && challenge.playing && !challenge.team`
- Daily: `daily_end_menu().is_some()`
- Gauntlet run: `gauntlet.playing && !gauntlet.team`

Online is already excluded by `online()` and `net_pause`, which cover TEAM. The menu passes these to hst-play's
`open_seats`, which went from private to `pub`. The match's end screen in hst-play still reads the globals, which is
correct inside a running match.

New test `drop_in_seats_follow_the_menus_own_match` covers a Gauntlet run: only 2P opens. A team-up Gauntlet does not
count as a run on this path.

## Verified

`tools/check.sh -p hst drop_in` passes (2 tests).

## Side effect

The HST_RESULT_RUN shot env no longer opens Gauntlet-only seats on the pause screen. It existed only for `--shot` of
the result menu.

## Limit

The menu's state stands for the flags only while the paused match is the one this menu launched. That is always true
over a local pause.

## Not verified / not 1:1

none (test and front-end fix only; nothing here needs the original game)
