# F124 Player card taps open the pick

On the local Ready to play? screen and the character select, a tap, click or ✕ on a player card now opens that
player's character pick. Before, it picked the card up to move it. Moving cards is by pointer drag only.

## Ready to play?

✕ on a plate no longer picks it up. It goes to the plate's existing "picked again" path: your own or a computer
player's card goes back to the select, unready. A tap is that same ✕. The drag was already there (F31a).

## Character select

- New `Menu::card_repicks` / `card_repick` in card_carry.rs. ✕ up on a card, or a tap on it: your own card or a
  computer player's is unreadied, and a computer added on the select gets 1P as its picker (com_cursor). Another
  person's card buzzes and nothing changes. A pick that is already open is left as it is.
- ↑ off the grid also goes up to the cards when a ready card could be opened again.
- New pointer drag: every card gets an `Act::Grid` hit under the column (card_carry::card_hits, called from
  roster.rs player_columns). `Menu::lifts_at` tells pointer/system.rs which presses can become drags, and
  carry_select / land_select (dispatched from assign_drag carry/land) swap the players, as on Ready to play?.
- Keys and pads no longer move cards. While a drag holds a card, their presses wait until it lands. The button
  guide's "Pick up / Put down / Swap / Cancel" prompts are gone; "Change" is shown on cards instead. B902's
  "cursor moves on to the next open card after a move" went with the key move.

## Tests

- pointer/tests.rs `a_tap_on_a_select_card_opens_its_pick_and_a_drag_swaps_two`: a finger tap reopens a
  computer's pick, a tap on another person's card does nothing, a finger drag swaps two slots, at 4 aspects.
- `dragging_a_player_card_swaps_two_slots` now expects a tap to reopen the pick.
- Key ✕ reopening: tests/carry_select.rs and tests/devices.rs. Existing key-carry tests (carry_picks, carry_select,
  devices, tour_roster) now drag through a shared `carry_select::drag` helper.
- `tools/check.sh -p hst main_menu`: 806 passed.

Spec review flagged that a key press mid-drag could still move the carried card through the leftover key-carry
code. Fixed by removing that code; keys now wait while a drag lasts.

## Not verified / not 1:1

- Not checked by eye in a running build; no screenshot taken.
- The front-end is ours to design, so there is nothing to match in the original.
- Known trade-off: on the character select, a finger drag that starts on the background of your own card now moves
  the card instead of scrolling the grid. Drags on the character tiles still scroll.
