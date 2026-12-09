# B977: Find a lobby info line over the lobby bar and Join

## Question

On the Find a lobby page, the bottom info line ("<name>'s lobby: OK joins, then you pick your characters.") was drawn over the navy lobby bar and the Join button. It showed at 16:9, 4:3 and 21:9.

## Cause

The page's foot was placed from the shared menu span (FOOT 426 plus the extra view height). So the bar and Join spanned 384..424 of the 448-unit screen, plus the extra height below. The info line's bar (`Draw::info`) covers 404..436, pinned to the screen's foot. That is 20 units of overlap at every aspect.

## Fix

The foot now ends 4 units above the info line's top (INFO_TOP 404, less the view's top offset). Join's bottom lands at 398, the same as the detail panels on other screens. The cards' room shrinks by 26 units, and the cards still fit above the bar.

Side effect: with the shorter room, 3 lobbies at 4:3 now lay out three across instead of two. The test `a_lone_card_still_goes_sideways` assumed two across. It now searches every aspect and count 2..6 for a page that ends in a lone card, then checks ←→ from it.

## Tests

- New test `the_foot_clears_the_info_line` in `crates/hst/src/play/main_menu/online/find_page.rs`. On main's code it failed with "1.3333334 1: [16.0, 384.0, 408.0, 40.0] under the info line at 404".
- It passes at 4:3, 16:9, 21:9 and 9:16.
- All 170 `main_menu::online` tests pass.

## Not verified / not 1:1

- No screenshot of the live page after the fix. Showing listed lobbies needs a running lobby search, so the layout test checks the geometry instead.
- The front-end does not have to match the original (PLAN.md), so there is nothing to match here.
