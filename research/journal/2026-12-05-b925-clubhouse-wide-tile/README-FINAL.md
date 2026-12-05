# B925: Clubhouse controller and the wide tile

## Problem

On the Clubhouse (main menu), the controller could not reach a wide tile. Daily spans both columns when the tile count is odd. Moving down from Challenge or Gauntlet skipped it and landed on Find a lobby. Moving up from Find a lobby or Mods skipped it too.

## Reproduced

New test `the_controller_reaches_a_wide_tile` in `crates/hst/src/play/main_menu/clubhouse/tests_hover.rs` failed on main's code:

    ↓ from Challenge: left FindLobby, right Daily

## Cause

`pill_step` in `crates/hst/src/play/main_menu/online.rs` charges double the sideways offset to the target's centre. A wide tile's centre sits between the two columns, so its cost lost to the tile two rows down.

## Fixes tried

1. Sideways offset measured to the tile's nearest edge (0 when its span covers the from-centre), as the brief suggested. This broke three existing tests: `cursor_walks_the_grids`, `arrows_reach_every_lobby_item`, `arrows_reach_every_row`. Narrow pills that only partly overlap also got 0 and lost alignment.
2. 0 when the target spans the whole from-pill. This broke `arrows_cross_the_lobby_cards`: a wide lobby button further down beat the nearer settings strip.

## Landed rule

A pill counts as straight on (no sideways cost) only when it:

- spans the whole from-pill across the move, and
- sits in the nearest line that way (nothing between).

Otherwise the old centre-based cost applies.

All 659 main_menu tests pass, the new one included.

## Not verified / not 1:1

- Exactness: none. The front-end is ours to design, not matched to the original.
- Not tried by hand on a real controller in the running game. Only the unit test covers it.
