# B1112: Mods grids scroll under the finger

**Task**: B1112: the Mods pages' grids get a scroll position of their own. A finger drag or flick moves the grid pixel for pixel while the highlight stays on its tile. Arrows still move the highlight and keep it in view. Before, a drag stepped the cursor a row per drag. B1091 did the home list and the Settings pages.

**Bug reproduced**: yes. New tests in `crates/hst/src/play/main_menu/mods_screen/grid_pull_tests.rs` failed on the base code:
- `a_drag_moves_the_tiles_pixel_for_pixel`: a tile stayed at y 309.6 after a 13.5 drag up.
- `the_arrows_keep_the_highlight_in_view`: a drag 4 rows down left the first row off view.

After the fix the 4 grid pull tests pass. They are the two above plus `another_tab_starts_at_the_top` (fails if the drag is not forgotten on a page switch) and `a_row_slides_out_at_the_top_and_top_follows`. The whole main_menu test set (886) passes, and clippy is clean.

## How

- New module `crates/hst/src/play/main_menu/mods_screen/grid/pull.rs`. The grid asks B1091's `pointer::pull::shift` how far it stands each time it is drawn, in menu units. When the cursor moves, the cursor's tile and the heading over its row are what get kept in view.
- The tiles are laid out from that pixel shift.
- A finger's pull on the Mods screen goes to the grid when its tiles are up with nothing over them: no popup, child menu, dropdown, on-screen keyboard, or the compact page's chosen-mod panel (see `pulls`). Otherwise the pull steps the cursor as before (B1078).
- The first whole line drawn goes back to the page's top line each frame (system `follow`). So picture fetching and the arrows' next scroll start from where the finger left the grid.
- Applies to Browse, Installed, My uploads, Upload's tiles and the texture packs list.
- Two small edits outside the task's listed files:
  - `pointer/point.rs` `pull_step` sends the pull to the Mods grid (5 lines).
  - `pointer/pull.rs` got `forget(screen)`, so a list can drop a finger's old place.

## Decisions

- A change of what the grid shows forgets the finger's place, so a new list starts at its top. This covers the page, the kind tab, the Show tab, sort, filters and search. Without it a new list would open part way down. It is also the reason for the two small edits outside the listed files.
- Unlike B1091's lists, a row partly over the grid's top is drawn and cut at the top edge. The grid already cut the row peeking at its foot (B426), so rows slide out pixel for pixel. The spec review flagged the earlier version, where rows popped out at the top, and this fixed it.
- The bottom edge keeps B426's rule: a row peeks in once 12 units show.
- On the texture packs list, a row partly over the top hides instead of being cut. Its own buttons would take taps over the pills above it.
- The scroll bar's thumb moves a line at a time, because it counts whole lines.

## Not verified / not 1:1

1. Not tried on a real touch screen, and not checked by eye with `HST_TOUCH=1` in this run. Only unit tests through the real Mods draw code and the pointer acts. Flick relies on B1091's shared pull path and is not tested separately here.
2. The scroll bar moves in whole lines, not pixels.
3. The bottom edge keeps the 12-unit peek rule, so a row entering from below appears once 12 units are in view.
4. The original game has no touch, and menus are ours to design, so there is nothing to compare against.

Before and after test logs are in `context/b1112/run1/` (git-ignored, not in the repo).
