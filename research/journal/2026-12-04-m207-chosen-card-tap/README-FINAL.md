# M207 Continue page and Join by code: chosen card tap area

## Done

- **Continue page tap follows the lift.** A chosen match card draws 3 units up (scaled by the card scale), but on the Continue page (`continue_screen.rs`) its tap rect stayed at the unlifted position. A tap on the lifted card's top 3 units missed, and the 3 units below it still hit. The rect now goes through `match_card::tap(rect, chosen, scale)`, as Find a lobby does since M205.
- **Join by code's found-lobby card does the same.** `code_page.rs` had the same unlifted tap area. It now passes its rect through `match_card::tap` too, so the card's hit rises 3 units (times the scale) when Join is chosen.
- **No drawing change.** Only the hit rect moved; what is drawn is as before.

## Tests

- `a_chosen_cards_tap_area_rises_with_it` in `continue_screen.rs`: the chosen card's hit sits 3·s above an unchosen neighbour's, and the two swap when the choice moves.
- `a_chosen_cards_tap_area_rises_with_it` in `code_page.rs`: the card's hit rises 3·s when Join is chosen.
- `tools/check.sh -p hst`: both pass.

## Not verified / not 1:1

- Front-end menus are ours to design (PLAN.md), so there is no original to compare against.
- Not tried by hand on a touch device; covered by the draw tests.
