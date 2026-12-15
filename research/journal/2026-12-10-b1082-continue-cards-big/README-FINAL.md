# B1082 Continue's saved-match cards are much bigger

Task: Continue's saved-match cards are tiny on a phone. Make the cards and their text much larger, using the empty space above and around them, and scroll sideways if they no longer fit. Check: `--shot Continue` with 4+ saves at 19.5:9 and 4:3.

## Reproduced

`HST_TOUCH=1 HST_MENU=continue-screen-five tools/shot.sh` on main, before the change:

- `context/b1082/before/wide.png` (1311x603) and `context/b1082/before/43.png` (960x720) show the cards in two rows of three. The layout is sized for five slots, so there is empty space around the cards.
- The new test `phone_cards_are_big_and_scroll` (in `crates/hst/src/play/main_menu/continue_screen.rs`) fails on main. At 19.5:9 with the phone's roughly 140% Auto Menu Size, the cards were drawn at 0.57 of their own size.

## Change

Only `crates/hst/src/play/main_menu/continue_screen.rs` changed.

- New `card_spots` lays the cards out in as few rows as makes them biggest. Sizing uses the five kept slots, so the card size does not change with the save count (B805).
- At least two whole cards fit across the row. The scale cap goes from 1.25 to 2.0.
- Ties go to the layout where all cards show, so a tall portrait view keeps a grid.
- A row wider than the room scrolls sideways one whole card at a time. The chosen card is centred where it can be. This reuses the menu lists' `home::list_shift` (B840).
- The room starts 6 units under the tab (was 16) and leaves 44 units on the left for the hand.

## Result

- The test passes. Cards are at least 0.9 at 19.5:9 with 140% menu size, at least 1.25 at 19.5:9 with 100%, and at least 1.1 at 4:3.
- The layout is one row. For each of five selections, the chosen card is whole on screen.
- `cards_fit_each_aspect` is updated for the scrolling layout.
- `tools/check.sh -p hst continue`: 30 passed.
- After shots in `context/b1082/after/`: `wide.png`, `phone.png` (874x402, phone menu size), `43.png`, and `phone-4th.png` (after three right presses: the row has scrolled and the 4th card is centred).

## Not verified, not 1:1

- The menu layout is ours. The front-end does not have to match the original, so there was no comparison with the original.
- Not tried on a real phone.
- No finger-drag scroll of the row. Tapping a part-shown card chooses it, and the row scrolls to it. A drag-scroll would follow B1091's list-scroll work.
- `continue_rematch.rs` and `continue_cup.rs` needed no change. They only draw the foot bar.
