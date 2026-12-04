# B899: Challenge match computer seats shown as joinable

## Bug

In a Challenge match, the pause menu's controller cards showed the computer opponent's seat as open ("to join").
A second pad could take over the opponent.

## Cause

`Menu::challenge_launch` (`crates/hst/src/play/main_menu/challenge_match.rs`) set `bots = [false; 4]`. So
`assign_kind` and `can_join` (`crates/hst/src/play/main_menu/assign.rs`) treated the computer seats as free.

## Fix

- `challenge_launch` now sets `bots = [false, true, doubles, doubles]`. In singles seat 1 (the opponent) is the
  computer's. In doubles seats 1-3 (partner and both opponents) are.
- `can_join` is `pub(super)` so the test can reach it.
- Match args are unchanged: `--pads` stays `k,-` (singles) or `k,-,-,-` (doubles). `args()` does not read `bots`.

## Test

`challenge_match::tests::challenge_computer_seats_not_joinable` (no disc needed). It launches singles and doubles,
checks `--pads`, then on the paused assignment checks that seat 0 is the keyboard and every other seat is
`Kind::Com` and not joinable. `tools/check.sh -p hst challenge`: 79 tests passed.

## Not verified / not 1:1

- The front-end and pause UI are ours to design (PLAN.md), so there is no comparison with the original.
- Not play-tested live with two real pads (unattended run). The test checks the menu state that draws the cards.
