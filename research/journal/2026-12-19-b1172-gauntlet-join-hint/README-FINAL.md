# B1172: the join hint on the button bar, singles Gauntlet

Report (user, 2026-12-19): the singles Gauntlet offers a second player a
seat nobody can take.

B1172 was split into parts. B1172a took the join bar off the
opponent's card. B1172b handled the pause menu's Controllers page. The
follow-up B1173 covered Challenge doubles played alone. This task checked the
merged result and found one leftover.

## Leftover

The button bar at the bottom of character select still said "Join" when the
spare controller was the last device used. This happened in singles Gauntlet,
Challenge and Daily, and in a doubles Challenge without Friends here.

## Cause

`Menu::can_join` (`crates/hst/src/play/main_menu/menu_impl.rs`) is what the
button bar (`legend.rs`) asks. It counted every computer seat as free and
never asked whether the contest locks it. B1172a fixed only the card's own
rule. Its shots missed the bar, because shot runs read no pads, so the
keyboard was the last device used.

## Fix

- New `Menu::contest_joinable` in `contest.rs` is the one rule.
- `can_join` and the card's `join_place` (`roster/card.rs`) both use it.
- B1173's separate condition in `join_place` moved into it.
- Normal local matches and online play are unchanged.

## Before (main, before the fix)

- New test `the_button_bar_says_join_only_where_a_pad_can`
  (`roster/join_locked_tests.rs`) FAILED on main's code: "Some(Gauntlet),
  doubles false, left: true, right: false". The bar said Join, though no card
  could be joined. Output: `context/b1172/test-before.txt`.

## After

- The same test passes. It covers Gauntlet, Challenge, Daily and a normal
  local match, singles and doubles. It checks that a press seats the pad
  exactly when the bar says Join.
- All 945 hst main_menu tests pass: `context/b1172/test-after.txt`.
- Shots of the fixed build:
  - `context/b1172/gauntlet-roster.png`: no join bar on the opponent.
  - `context/b1172/gauntlet-roster-doubles.png`: the partner keeps it.

## Why B899's check missed it

B899 fixed only the Challenge match launch. Its test checked only the
Challenge's controller-card state (`assign_kind`), built from the launch's
menu. It never looked at the Gauntlet, nor at character select's card or
button bar.

## Not verified / not 1:1

- This is a front-end matter of our own. Nothing in the original game is
  there to match.
- No real second controller was used.
- The button bar fix is shown by the test only. There is no shot, because
  shot runs read no pads.
- No Daily or Challenge shot was taken.
- A doubles Challenge with Friends here is tested for the card (B1173's
  test), not for the button bar.
