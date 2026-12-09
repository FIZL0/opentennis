# M213 Find a lobby: cards fill the room

## Done

- **Few lobbies grow to fill the page.** `geo()` in `crates/hst/src/play/main_menu/online/find_page.rs` sized cards for a full 6-card page, capped at scale 1.25. With 1-3 lobbies the cards stayed small and left empty room around them. A page with fewer cards than a full page now lays them out for just its own cards (`match_card::grid(shown, shown, cap, room)`), so they grow. A full page keeps the full page's grid.
- **Cap raised.** `MAX_SCALE` went from 1.25 to 2.0.
- **Off-page cards keep full-page size.** A new `Page.full` field holds the full page's scale (with `cols`, the full page's columns), so cards the arrows reach off the current page are placed as before.
- **←→ from a lone card.** A page laid out for its own cards can leave a short last row (3 lobbies at 4:3 go 2 + 1). ←→ from a card with nothing beside it in its row now goes to the nearest card that way on the page; before, it did nothing while the legend still showed Move (`legend_lists_what_each_screen_handles` caught it). Test: `a_lone_card_still_goes_sideways`.
- **Uniform scale.** Cards scale uniformly, never stretched. `match_card.rs` was not changed; it was not needed.

## Tests

- `find_page::a_few_lobbies_fill_the_room`: at 4:3, 16:9, 21:9 and 9:16, with 1, 2, 3, 6, 8 and 13 lobbies, every page's cards (the last one partial):
  - stay in the cards' room, clear of the pills (including the 3 x scale lift of the chosen card), the bar / Join and the page line;
  - do not overlap each other;
  - keep the card's aspect;
  - stay between a full page's scale and the cap;
  - for 1-2 cards on a single page, are at least 1.2x a full page's scale.
- All 6 `find_page` tests and the `legend` tests pass.

## Shots

- Release build with a temporary, uncommitted `HST_SHOT_LOBBIES` knob on the `HST_MENU=lobbies` sample (reverted before commit). `tools/shot.sh` at 1280x720, 960x720 and 1680x720 with 1, 3, 6 and 9 lobbies, in `context/m213/run1/` (not committed).
- In all of them the cards fill the room, with no overlap on the pills, bar or page line.
- One lobby at 16:9 fills nearly the whole height between the pills and the bar. At 4:3, 3 lobbies go in 2 columns (2+1), the best fit there.

## Not verified / not 1:1

- The front-end page is ours to design (PLAN.md); there is no original to compare against.
- Already there before this task, outside its scope: the bottom info line ("Lobby 0's lobby: OK joins…") is drawn over the navy foot bar at every aspect. The bar's position did not change here. Filed as a follow-up.
