# F31b — 1P carries players between slots on the local character select

## What landed

- On the local character select, while players still pick, 1P can move players between slots, as on the Ready to play? screen (F31).
  The carry logic is F31's `card_carry.rs`, shared, not copied.
- 1P's ↑ on the grid's top row, or ↑ once 1P's own pick is in (where ↑ did nothing before), goes up onto the player cards (new `Menu::card_hover`), but only when some card could move.
  - The hovered card rings white (`frame::focus`).
  - ←/→ move between cards by on-screen position (`online::pill_step` over the column rects).
  - ✕ picks the hovered card up, if it can go anywhere. The arrows carry it.
  - ✕ on another card swaps the two players: seats/devices, computer flag, picks (including readiness), scroll, and the cursor a human moves for a computer player (new `Menu::swap_com_cursors`).
  - ✕ on its own card puts it down.
  - ✕ on a card it can't trade with (it would leave 1P's slot without a controller) keeps it up with a buzz (Sound 1).
  - ○ while carrying puts it back, and hover returns to its slot. ○ or ↓ while just hovering goes back down to the grid.
- Only 1P's device is held up. The other players keep picking; the test checks that 2P moves its cursor while 1P carries.
- When 1P drops its own card on another human's slot, the pads trade slots. The pad now on 1P's slot drives the menus from its own grid, with nothing held up on the cards for it. The old 1P pad picks on.
- Leaving the select (everyone ready → Ready to play?, or Back) clears any hovered or held card.
- Only 1P's device works the cards on the select. Ready to play? also lets the keyboard carry, but on the select the keyboard may be another player who is still picking.
- Both of these came from the spec review.
- Off while a name picker is open, online, and in a cup or Challenge (`carries_cards`).
- Behaviour change: 1P's ↑ on the grid's top row used to jump to the first tile (Random card). Now it goes up onto the cards, when a card can move.

## Look

- The carried column lifts via `card_carry::lift`/`over` (already used in `roster.rs` `player_columns`), with the gold ring on the target.
- `roster.rs` calls `card_carry::hover_ring` after the columns on the local select.
- Legend: hovering shows Move, Pick up, Back. Carrying shows Move, Swap / Put down, Cancel.
- On the grid's top row, 1P's Move label reads "Character / Players". Once 1P's pick is in, it reads "Players / Court" (↑ cards, ↓ court strip).
- `HST_MENU=select-carry` shot preset (`card_carry::select_demo`, called from `demo`): doubles, 1P keyboard picking, 4P computer (ready) carried over 2P's slot.

## Code

- `crates/hst/src/play/main_menu/card_carry.rs`: `carries_cards` includes `Screen::Chars`; `carry_over` reads `card_hover` on the select; `select_cards`, `up_to_cards`, `card_rects`, `hover_ring`, `select_demo`.
- `menu_chars_step.rs`: `select_cards_step`. It runs before the computer-player cursor wrapper (`with_com_cursor`) in `chars_step`, because a swap moves cards.
- `main_menu.rs`: `card_hover` field.
- `com_cursor.rs`: `swap_com_cursors`.
- `legend.rs`, `roster.rs`.
- Tests: `tests.rs` and `tests/carry_select.rs`.

## Checked

- `p1_moves_4p_onto_2p_on_the_select`: in doubles, 1P (not ready) picks up 4P's card and drops it on 2P's slot. Devices, picks and readiness swap. 2P keeps picking while 1P carries. ○ cancels. A computer player can't take 1P's slot. ○ returns to the grid.
- `p1_hands_over_and_nothing_stays_held`: the hand-over and the clear on leaving the select (third test).
- `a_carried_card_on_the_select_draws_and_is_explained`: 21:9 to 9:16, quad pool, legend words.
- All 444 main_menu tests pass.
- Shots `context/f31b/select-carry-169.png` (1280×720) and `context/f31b/select-carry-tall.png` (720×1000) looked right. The lifted 4P card sits over 2P with the gold ring, the dashed outline is left on 4P's slot, and the legend reads Move/Swap/Cancel.

## Not verified / not 1:1

- The select's front end is ours to design (PLAN.md: menus don't have to match the original). There is nothing to compare against the original.
- No mouse or touch drag on the select. F31a covers drag on the Ready to play? screen only.
- In the shots, the computer seats with no pad connected show the normal "Connect a controller to join" prompt (shots read no pads). So 2P's card under the held one looks empty.
- No player-card slide animation on swap; the cards jump, as on F31.
