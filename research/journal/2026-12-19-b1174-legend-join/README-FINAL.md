# B1174: button legend offers Join with no seat to take

Follow-up to B1172a and B1173, found by reading the code. On the character
select, the button legend at the bottom offered "Join" to a spare controller
(the last-used device, with no seat) where its press takes no seat: singles
Gauntlet, Challenge and Daily, and doubles Challenge played alone (Friends
here off).

## Cause

In `crates/hst/src/play/main_menu/legend.rs`, both `acts` (the `Screen::Chars`
arm) and `drivers` (which adds the last-used device) asked only
`Menu::can_join()`. That knows nothing of contest picks, so it said yes.
`contest_step` then swallows the press.

## Before (main's code, 42e5e17a)

- New tests in `crates/hst/src/play/main_menu/legend_join_tests.rs` FAILED,
  each with "left: true, right: false" on the pad's entries:
  - `gauntlet_offers_join_for_the_partner_only` ("singles")
  - `daily_offers_join_for_the_partner_only` ("singles")
  - `challenge_singles_offers_no_join`
  - `challenge_doubles_offers_join_with_friends_here_only` ("alone")
- The normal local match test `a_local_match_offers_join_until_full` passed
  there, as it should.
- Output: `context/b1174/test-before.txt`.
- After that run one test setup was corrected. `challenge_singles` also tried
  Friends here on, but Friends here plays every Challenge as doubles, so that
  case moved to the doubles test. The failures on main came from the "Friends
  here off" case, which is unchanged.

## Fix

New `can_take_seat(m, dev)` in `legend.rs`, used in both places in place of
the bare `can_join()` check. Outside a contest it is `can_join()`. In a
contest it allows only a doubles partner's free seat, and a Challenge's only
with Friends here on. Once the partner's seat is taken, a third controller
is offered no Join. The press itself and `can_join()` are unchanged.

## The tests

Each test compares three things:

1. the pad's legend entries,
2. the whole merged strip,
3. the real press (does the pad get a seat).

## After

- The same tests pass, and so do all hst main_menu tests. Output:
  `context/b1174/test-after.txt`.

## Not verified / not 1:1

- This is a front-end addition. Nothing in the original game is there to
  match.
- Checked by test only. No screenshot, and no real second controller.
