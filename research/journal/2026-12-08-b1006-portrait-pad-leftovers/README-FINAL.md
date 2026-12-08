# B1006: Portrait touch-pad leftovers removed

B1004 made the on-screen touch pad landscape-only: its shoulder row (L1, R1, Select, Start) always sits along the top
of the window, on any window shape. The menus still had a portrait branch from before that change.

## Cause

`Reach::of` in `crates/hst/src/play/main_menu/safe_reach.rs` treated an upright window (height greater than width) as
having the pad low on the screen. It set `pad_top` from the row's top edge and left `row` empty.

## Reproduction

A new test, `safe_reach::tests::upright_window_keeps_the_row_along_the_top`, uses an upright 402 x 874 phone window
through `touch_grid`. On main it failed with `upright: the shoulder row along the top`, because `reach.row` was None.

On an upright window this caused:

- The Clubhouse header (pads, disc, version) was pulled up above the row's top edge.
- The Clubhouse view did not keep clear below the row.
- The online lobby's lane and face clearance was off.

## Fix

- Removed the `Reach::pad_top` field and the upright branch. `row` is always the row's bottom.
- Removed the upright assertions in `window_and_pad_in_menu_units`.
- Removed the `pad_top` check in `pad_lane::width`.
- Removed the Clubhouse bar's upright foot case and its `pad_top` filter.
- Removed the same two `pad_top` checks in `crates/hst/src/play/main_menu/online/lobby.rs`. That file was not on the
  task's list, but it had to change to compile once the field went.

## Verification

`tools/check.sh -p hst` with these filters, all passing, the new test included:

- `safe_reach` (3)
- `pad_lane` (2)
- `clubhouse` (56)
- `lobby` (72)
- `corner` (4)

## Not verified / not 1:1

- No on-device check of an upright phone. This is a runner task with no device, and menus don't have to match the
  original anyway.
- Front-end layout only. Nothing gameplay changed.
