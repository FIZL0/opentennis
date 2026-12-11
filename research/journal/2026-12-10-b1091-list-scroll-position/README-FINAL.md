# B1091: menu lists scroll under the finger

**Task**: B1091: menu lists get a scroll position of their own. A finger drag or flick moves the list pixel for pixel while the highlight stays on its row. Arrows still move the highlight and keep it in view. Before, a drag moved the highlight in whole-row jumps (B1078).

**Bug reproduced**: yes. New tests in `crates/hst/src/play/main_menu/pointer/pull_tests.rs` failed on the base code:
- `a_drag_moves_the_rows_pixel_for_pixel`: row 1 moved up 0, the finger 13.6.
- `the_arrows_keep_the_highlight_in_view`: a long drag moved the highlight to row 6 instead of scrolling.

After the fix all 4 pull tests pass, the whole main_menu test set (880) passes, and clippy is clean.

## How

- New module `crates/hst/src/play/main_menu/pointer/pull.rs`. The pointer system now sends a vertical list drag or flick as one "pull": the finger distance in menu units, plus the whole rows gone.
- Screens whose lists have their own scroll position keep the pull: the home list on the Main screen (when the Clubhouse and Continue screens are not up), and the Settings pages Display, Graphics, Advanced, Sound, Mod Settings, Touch Controls and Gameplay.
- Each list asks `pull::shift` as it is drawn and stands where the finger left it.
- When the cursor moves (arrow or tap), the list moves only as far as it needs to show the chosen row.
- The list is held at its ends. Turning the finger back moves it at once.
- Every other list still steps its cursor a row per row's height (B1078 behaviour). Sideways drags are unchanged.

## Decisions

- A row only partly in the list's room is hidden, because the menu drawing has no clipping. So rows appear and disappear whole at the edges, while the rows themselves move pixel for pixel.
- After a drag, the list keeps its place until it goes undrawn for half a second (its screen left); coming back, it follows the highlight again (spec review: an old drag came back after visiting another screen; test `a_left_list_forgets_the_drag`).

## Not verified / not 1:1

1. Not tried on a real touch screen, and not checked by eye with `HST_TOUCH=1` in this run. Only unit tests through the pointer system and the real Settings and home draw code.
2. Partial rows at the list's edges are hidden rather than clipped.
3. Lists not converted yet (still whole-row cursor steps on drag). Filed as follow-ups:
   - B1112: Mods pages' grids.
   - B1113: Settings' Controls table, the tournament list, the online hosts list (these share the home list's drawing but have no screen hook yet), Continue, Daily, Gauntlet ladder, Challenge list and lobby lists.
4. The original game has no touch, so there is nothing to compare against. Menus are ours to design.
