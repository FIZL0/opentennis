# M205 Find a lobby page fixes (from F77's review)

## Done

- **Up to the pills keeps the page.** From page 2 or later, Back / Join by code / Refresh jumped back to page 1. The page is now remembered in a new `View::lobby_page` field (online.rs). `find_page::walk` sets it from the card the cursor left or landed on, and `geo` shows it while a pill is chosen.
- **Off-page cards use full-page columns.** They were placed with this page's column count, so a short last page laid them out wrong. `card_rect` now places them in a full page's columns. Later pages' rows run on under this page; earlier pages' rows stack above the pills. `step` sends ↑ from the page's top row only to the pills, ↑ from the pills to the previous page's bottom row, and ↓ from the bottom row to the next page.
- **Page N of M line clears the cards.** With more lobbies than one page holds, the cards' room loses an 18-unit strip at its foot (`Page::line`), where the line is drawn. The page size is computed for that smaller room.
- **Chosen match card tap matches its drawing.** A chosen card drew 3 units up (lift) but its tap area did not move. New `match_card::tap` lifts the hit rect by the lift times the card scale. Used on Find a lobby.
- **Not changed:** the Continue page (`continue_screen.rs`) and Join by code's card (`code_page.rs`) have the same unlifted tap area. Those files were not on this task, so a follow-up was filed (M207).

## Tests

- `find_page::walking_the_pages_keeps_the_line_clear_and_the_page_shown`: 4 aspect ratios, 40 lobbies, every page 2 and later. Checks that the line clears the cards, ↑ from the top row reaches the pill with the page kept, ↑ from the pills reaches the previous page, ↓ from the previous page's bottom row reaches this page, and the previous page sits in full-page columns above the pills.
- `match_card::a_chosen_card_is_tapped_where_it_is_drawn`.

## Not verified / not 1:1

- The front-end page is ours to design (PLAN.md); there is no original to compare against.
- Not looked at in a live window and no screenshot taken. Checked by layout tests only.
