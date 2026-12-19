# B1173: no join bar on a Challenge partner played alone

Follow-up to B1172a, found by reading the code. In a Challenge doubles
played alone (Friends here off), the computer partner's card on the
character select shows the "to join" bar when a spare pad is connected,
but pressing does nothing.

## Cause

`join_place` in `crates/hst/src/play/main_menu/roster/card.rs` counted the
partner's seat (player 2) as joinable. `co_op_seat_step`
(`clubhouse/co_op.rs`) seats player 2 only when `co_op()` is true (Friends
here on). Without it, `contest_step` swallows the press.

## Before (main's code, ebe971d8)

- The new test `a_challenge_partner_joins_only_with_friends_here` in
  `crates/hst/src/play/main_menu/roster/join_locked_tests.rs` FAILED:
  "Solo, left: [1], right: []", i.e. a bar on 2P where none was wanted.
- Output: `context/b1173/test-before.txt`.

## Fix

`join_place` gives no place in a Challenge without Friends here.

## The test

1. Open a doubles Challenge alone. No bar on 2P, and a spare pad's ✕ takes
   no seat.
2. Go back to the match list, turn Friends here on with □, and open the
   match again. The bar is on 2P, and the ✕ seats the pad.

## After

- The same test passes, and so do all hst main_menu tests (943). Output:
  `context/b1173/test-after.txt`.

## Why no earlier check missed it

The "still broken after B928" remark on the task is unrelated. B928 is
about leaving an online lobby, not the character select, so no missed check
needs explaining.

## Not verified / not 1:1

- This is a front-end addition. Nothing in the original game is there to
  match.
- Checked by test only. No screenshot, and no real second controller.
- The button legend problem (the "Join" shown with no seat to take) was
  found by reading `legend.rs`, not reproduced. It is filed as follow-up
  B1174.
