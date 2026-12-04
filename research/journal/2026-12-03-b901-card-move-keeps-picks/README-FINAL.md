# B901: after a card move, every card showed Wendy

## Report

User play-test on 2026-12-03, a concept build: after a 3P computer card with the ? Random tile picked, every card
showed Wendy.

## Reproduction on main

Menu tests, keyboard for 1P, a pad for 2P, computer players added on the select, 3P picked, and 4P's pick left open
with its grid cursor moved to Random. Then 1P moved 2P's card.

On the character select every card kept its own character, costume, Random and readiness after the move. I could not
make a card show another card's pick with the keyboard.

## What the screenshot most likely shows

Nothing moved there. Two existing rules explain it:

- A computer player that 1P adds starts on the last pick anyone readied (B269). So ✕ over and over gives the same
  pick in the next free costume.
- Its card only changes when ✕ lands on a face (B799). The COM cursor roams apart from the card.

So 3P's card said Wendy (the last pick readied, by 1P) while its cursor sat on the ? Random tile. The other added
computers also started on Wendy, in other costumes. That reads as "every card shows Wendy", but no move changed a
card.

## The defect found

A card move on the Ready to play? screen (keyboard carry, and mouse or finger drag) traded the two players' slots but
left a computer player's open pick on the old slot. That covers its COM cursor (where it sits on the grid) and which
person picks for it. Only the select's own move carried those.

Fix: the shared slot swap now carries them for every move. In `crates/hst/src/play/main_menu/card_carry.rs`,
`swap_players` also calls `swap_com_cursors`. The select's separate call is removed from
`crates/hst/src/play/main_menu/menu_chars_step.rs`.

## Test

`crates/hst/src/play/main_menu/tests/carry_picks.rs` has two tests:

- `each_card_keeps_its_pick_through_a_move_on_the_select`
- `each_card_keeps_its_pick_through_a_move_on_ready_to_play`

The Ready to play? one fails without the fix and passes with it. The select one passes on main too (the select's move already carried the COM cursor); it guards the select now that the shared swap does that job. The mouse or finger drag on Ready to play? goes through the same swap but has no test of its own. Run with `tools/check.sh -p hst carry_picks`.

## Not verified / not 1:1

- The concept build's exact steps from the screenshot were not reproduced. The report came from a touch device on a
  concept build; the reproduction above used the keyboard and a pad on main.
- If Wendy-on-every-card still shows after this change on main, a recording of the exact steps is needed before
  more work.
- The character select is our own front end, not a 1:1 port of the original. No comparison with the original applies.
