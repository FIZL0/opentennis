# B1172b: Gauntlet opponents' seats could be taken from the pause menu's Controllers page

## Bug

In a Gauntlet match, the opponents' seats could be taken over from the pause menu's Controllers page. Two parts:

1. The launch set every `bots` flag to false, so the menu held the opponents' seats as free. This is the same
   failure as B899 (Challenge).
2. What a player sees: the pause's Controllers page does not use the launch's menu. `opened` (`main_menu/pause.rs`)
   builds a fresh `Menu`, with `bots` from the match's human seats. So the opponents read Computer, but with an
   "Open Seat" button, and a spare controller's X could take them.

## Cause

- `gauntlet_launch` and `gauntlet_launch_doubles` (`crates/hst/src/play/main_menu/gauntlet/step.rs`) set `bots` all
  false.
- T38 (2026-12-05) made `drop_in_open` read the menu's own gauntlet/challenge/daily state. That state is always empty
  in the fresh menu `opened` builds, so every paused local match counted as a plain local one. This hit Challenge and
  Daily too.

## Fix

- Singles launch: `bots = [false, true, false, false]`. Doubles launch: `bots = [false, false, true, true]`, so the
  partner's seat stays open to a second human.
- New `Menu::match_open`, filled in `opened` from `match_stats::next::drop_in_open` (the flags the launch set).
  `drop_in_open` uses it.
- The `drop_in_lineup` added by T38 is removed. The tests still do not read the process-wide flags, so T38's race
  stays fixed.
- Test `only_the_paused_matchs_open_seats_change_hands` (`drop_in.rs`) replaces T38's test. It covers gauntlet singles
  and doubles, challenge, and local: it presses X on a spare pad and triangle on each seat.
- Three B904 tests in `tests_doubles.rs` now expect the opponents' bots to be true.

## Test

- `gauntlet_computer_seats_not_joinable` fails on main's code: singles seat 1 was `(Free, true)`, wanted `(Com, false)`.
  It passes after the fix.
- `tools/check.sh -p hst main_menu`: 941 passed.

## Reproduced on main (before the fix)

- Shot `context/B1172b/run1/before.png`: a main build of 2026-12-11 (after T38), Gauntlet flag on through
  `HST_RESULT_RUN=1`, `HST_PAUSE=6 HST_PAUSE_SETTINGS=assign`, `--play --singles --pads k,-`. The opponent's card
  has "Open Seat".

## After the fix

- `context/B1172b/run1/after.png`: singles, no "Open Seat".
- `context/B1172b/run1/after-doubles.png`: only 2P, the partner, has "Open Seat".
- `context/B1172b/run1/after-local.png`: a normal local match keeps "Open Seat".

## Not verified / not 1:1

- Not played with two real controllers (unattended run; the tests press the pad).
- The shots used the `HST_RESULT_RUN` switch, not a run started from the Gauntlet menu.
- The single line in `opened` that fills `match_open` is shown by the shots, not by a unit test.
- Challenge and Daily are covered only by the test, with no shot.
- The menus are ours; there is nothing to match in the original.
