# B902: Character select cursor after a card move

Play-test report (user, 2026-12-03): with 1P and 2P ready and 3P/4P open, moving P2's card onto an open slot left
the cursor on the card that had just moved. To add a computer player in the next empty slot, the player had to
move the cursor again.

## Reproduced

On main, with a menu test: doubles, keyboard 1P and a pad 2P both ready, 3P and 4P open. 1P goes up onto the
player cards, picks up 2P's card and drops it on 4P's slot. The cursor stayed on the card it dropped, now in 4P's
slot.

## What changed

- `crates/hst/src/play/main_menu/menu_chars_step.rs`: the select's drop. After a successful move, 1P's cursor goes
  to the first open card (one that takes a computer player) after the moved card's old slot, in slot order,
  wrapping round.
- `crates/hst/src/play/main_menu/card_carry.rs`: the helper `open_card_after` that finds that card.
- With no open card left, the cursor stays on the moved card, as before. When the move handed 1P's slot to another
  device, the cursor still leaves the cards, as before.

## Decisions

- "Next open slot" is counted from the moved card's old slot. So moving 2P away lands on 3P, as the user asked.
- The Ready to play? screen's move is unchanged. The task names the character select only.

## Test

`crates/hst/src/play/main_menu/tests/carry_picks.rs`, `the_cursor_moves_on_to_the_next_open_card_after_a_move`.
It also checks that ✕ there adds a computer player, and that with every card full the cursor stays on the moved
card. It fails without the fix and passes with it: `tools/check.sh -p hst carry_picks`.

## Not verified / not 1:1

- Not tried on the touch build or in a live window. Menu tests only.
- The character select is our own front end, so there is no comparison with the original.
