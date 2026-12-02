# B816c: main menu tile order

On the main menu's clubhouse screen, Match is now the top-left tile and Continue the bottom-right one. Before, Continue was top left and Match top right.

## Order

`rows()` in `crates/hst/src/play/main_menu/clubhouse.rs` now builds the tiles in this order: Match, Rematch (when there is one), Tournament, Challenge, Gauntlet, Daily, the update tiles (Mod updates, Update), Continue (when there is a saved match), then online's pills, the switch, Mods, Settings, Extras, Quit. The rest keep their relative order.

Cursor start, back-out return and pointer hit areas all come from the row order and the layout, so they follow with no extra code. Arriving home (sel 0) lands on Match. Back from a page goes to the tile that opened it, found by row; the existing `tests_back` covers Continue. Each tile's pointer box comes from the layout in row order.

## Tests

New `crates/hst/src/play/main_menu/clubhouse/tests_order.rs`:
- `match_first_continue_last` checks the tile order with and without Rematch and with no saves, and that row 0 is Match.
- `match_top_left_continue_bottom_right` checks at 16:9 and 4:3 that Match's tile is top left and Continue's is the bottom tile reaching the right edge (in the right column with six tiles). A tap in the middle of the Match and Continue tiles picks their row.

Tests that assumed Continue or Rematch was row 0 now look the row up instead: `continue_screen.rs` (`continue_screen_steps`), `home.rs` (`a_match_comes_back_on_local`, `continue_card_clears_quit`), and `tests/setup_pickers.rs` (`rematch_replays_the_setup`, `first_server_random_and_the_rule_reach_the_match`).

`tools/check.sh -p hst main_menu`: 697 tests pass.

## Shots

Captured in `context/b816c/run1/` (git-ignored), with `HST_CLUB_HOUR=12` and `HST_MENU=main`, `continue-one` or `continue`, at 1280x720 (16:9) and 960x720 (4:3):
- No saves: five tiles, Match top left, Daily wide at the bottom.
- One save: Continue bottom right.
- A save plus Rematch (seven tiles): Rematch top right beside Match, Continue as the wide bottom tile.

Checked by eye.

## Not verified / not 1:1

- The front-end is ours to design (PLAN.md), so there is nothing in the original to match.
- With an odd number of tiles (Rematch up, or an update tile), Continue is the last tile and spans both columns along the bottom, as the layout's odd last tile always does. It reaches the bottom right corner but is not only in the right column.
- The list-style menu (`HST_MAIN_STYLE=list`) keeps its old order; the task names only the Clubhouse.
