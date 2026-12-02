# B828a — Local character select: ready players stay on their own card; open slots are "✕ Add CPU" cards

## What landed

- Before, when a human readied, their cursor moved on to pick for a free computer slot (the COM cursor, B799). Now it stays on their own card, and no computer pick starts.
- Slots nobody holds show an open card: "Connect a controller to join", the lead's ✕ button and "Add CPU" (`roster/card.rs` `add_com_card`).
- 1P reaches the open cards with ↑ above the grid, the same way F31b reaches the player cards (`card_carry` `up_to_cards` now also goes up when an open card exists).
- ✕ or A on an open card adds a computer player there (`add_com_at`). It starts on its automatic pick (or the last pick readied, as B269 had it), and the COM cursor opens for 1P.
  - ✕ on a face picks it, and 1P goes back to its own card.
  - ○ while picking removes it, and the slot opens again (`drop_added_com`).
- On the Ready to play? strip, ✕ on an open slot's plate adds a computer the same way, and goes back to the select with its pick open (`confirm_add_com`).
- □ Remove on a computer's plate (F33) now leaves the slot open, instead of sending everyone back to pick for it.
- Start goes once every person is ready (`coms_fill_at_start`). Slots still open, and added computers left unpicked, fill with their automatic pick (`fill_coms`). The Start button then reads "CPU fills the rest", and the legend offers Start.
- Once every person is ready, the select stays on Choose your player while slots are still open. 1P uses ↓ to reach the strip. Auto-Confirm still happens once every card is ready.
- Cups, Challenges and online lobbies are unchanged (`adds_coms` is false there).
- A pad joining an added computer's seat takes it over (`com_seat_taken`).
- A computer added before the select (on the controllers screen) is picked by 1P once 1P's own pick is in, as before.
- Legend: "Add CPU" on an open card or plate, "Remove" while picking for an added computer. The card pills are hidden while 1P hovers the cards.

## Look

- New `HST_MENU=select-add-cpu` shot preset (`com_join::demo`).
- Shots `context/b828a/select-add-cpu.png` (2048×1152) and `context/b828a/select-add-cpu-tall.png` (720×1000): three dashed open cards, each reading "Enter Add CPU"; the legend reads Add CPU; Start reads "CPU fills the rest".

## Code

- `crates/hst/src/play/main_menu/com_join.rs` (new): adding, removing and filling the computer seats on the local select; `demo` for the shot preset.
- `card_carry.rs`: `up_to_cards` also goes up onto an open card.
- `roster/card.rs`: the open card (`add_com_card`).
- `com_cursor.rs`, `confirm.rs`, `menu_confirm_step.rs`, `menu_chars_step.rs`, `card_remove.rs`, `legend.rs`, `tabs.rs`, `plate_emote.rs`, `roster.rs`, `main_menu.rs`, `menu_impl.rs`: the hooks into the existing select, Ready to play? and legend code.
- Tests: `tests/com_join.rs` (new) and the older test files listed below.

## Checked

- `tests/com_join.rs`:
  - `p1_adds_a_computer_on_an_open_card` (doubles): 1P readies and stays put, with 3 open slots and no computer pick. ↑ then ✕ adds 2P's computer and opens its pick. ✕ picks it. 3P is added, then ○ removes it. Start fills 3P and 4P with distinct picks.
  - `ready_people_stay_on_their_own_cards` (two people): 2P can't go up onto the cards.
- `tests/card_remove.rs` now covers ✕ on an open Confirm plate adding a computer.
- About 14 older tests that encoded the old "ready → computer pick" flow were updated: `com_picks`, `carry_select`, `plate_emote`, the pointer test `taps_from_main_menu_to_match`, `tabs`, and `card_remove`.
- `tools/check.sh -p hst main_menu`: 481 passed.
- The shots above looked right.

## Not verified / not 1:1

- Front-end only, ours to design (PLAN.md: menus don't have to match the original). The select differs from the original, so there is nothing to compare against.
- A mouse or touch tap on an open card is B828b, not done here. On touch, after readying, a tap on the court/umpire row moves to the strip.
- Shots read no pads, so the shots show the keyboard only.
- Only 1P adds computers (↑ onto the cards is 1P's path, F31b). Other players can't.
- ○ removes only a computer added by ✕ here. Computers added before the select are picked as before, and are removed with □ on their card.
- Kept beyond the brief's letter, since without them the strip contradicts the select. ✕ on an open plate of Ready to play? adds a computer. The Start button reads "CPU fills the rest". F33's □ Remove leaves the slot open instead of going back to the select. 1P's card pills are hidden while hovering the cards, so the legend probe stays exact.
- Computers added on the controllers screen (B216) are slots the player asked for, not free ones, so 1P still picks for them once its own pick is in. If that should change, it's a follow-up.
- Until B828b lands, touch players get computers only through Start's automatic picks.
- `assign.rs` (on the task line) needed no change.
