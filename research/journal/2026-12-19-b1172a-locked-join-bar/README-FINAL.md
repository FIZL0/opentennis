# B1172a: no join bar on a locked opponent's card

Report (user, 2026-12-19): in the singles Gauntlet's character select, a
second controller is offered "to join" on the opponent's card, but pressing
does nothing.

## Cause

The join bar's rule, `join_glyph` in
`crates/hst/src/play/main_menu/roster/card.rs`, listed every computer seat as
joinable. It never asked `contest_locked`. `contest_step` ignores the press
on that seat, so the bar was a promise the game then broke. Because the bar
also kept the opponent's card from being the compact "locked in" card, that
card showed a full roster too.

## Before (main's code, 102527a7)

- Release build of main, `HST_MENU=gauntlet-roster HST_LEGEND=xbox
  tools/shot.sh`: "(A) to join" across 2P's card. Shot:
  `context/b1172a/before.png`.
- The new test fails with the old rule. The rule was only moved into its own
  function, `join_place`, so this is the old behaviour:
  - `locked_opponents_show_no_join_bar` FAILED: "Gauntlet, doubles false:
    bars on [1]".
  - `open_seats_keep_their_join_bars` FAILED: Gauntlet doubles gave
    [1, 2, 3] instead of [1].
  - Output: `context/b1172a/test-before.txt`.

## Fix

`join_place` leaves locked seats out of the order pads take seats in. A
locked seat gets no bar and a spare pad's press there takes no seat.

## After

- The same shot command gives the compact "Opponent / Drawn at each rung"
  card and no bar: `context/b1172a/after.png`.
- `gauntlet-roster-doubles` keeps the bar on the partner (2P) and shows none
  on 3P or 4P: `context/b1172a/after-doubles.png`.
- The hst main_menu tests pass (942).
- New tests in `crates/hst/src/play/main_menu/roster/join_locked_tests.rs`:
  - Gauntlet, Challenge and Daily, singles and doubles: locked seats have no
    bar, and a spare pad's press takes no seat in singles.
  - Gauntlet and Daily doubles partner, and normal local singles and doubles:
    the bars stay, and the press does seat the pad.

## Why B899's check missed it

B899 fixed only the Challenge match's pause menu Controllers page (its test
checks `assign_kind` there). It never looked at the character select, nor at
the Gauntlet. The Gauntlet's pause menu is B1172b, still open.

## Not verified / not 1:1

- This is a front-end addition. Nothing in the original game is there to
  match.
- The shots used a pretend spare Xbox pad (`HST_LEGEND`), because shot runs
  read no real pads. It was not tried with a real second controller.
- Challenge and Daily were checked by test only, with no shots.
- Challenge doubles played alone (no Friends here) still shows the bar on the
  partner's card. This is a separate bug, found by reading the code, not
  reproduced, and it is tracked as follow-up B1173.
