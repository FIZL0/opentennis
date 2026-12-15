# B1032: Gauntlet backdrop stops at the safe zone

## Problem

The Gauntlet's background (the orbit stage sky and the dusk photo) stopped at the safe zone. On notched phones, or with
the Safe Area margin, that left bare bands at the window edges.

## Fix

- `crates/hst/src/play/main_menu/gauntlet/draw.rs`: the stage and photo are now drawn over
  `m.grid.reach.out_to_window(m.grid.view)`, as the Clubhouse does, instead of the view. The pages stay inside the view
  (`page_area` unchanged).
- `crates/hst/src/play/main_menu/render.rs`: `Tex::Backdrop(_)` is added to the quads the B924 bleed copies out past the
  view. Before, only Solid, Sheet, CourtMod and Soft were, so a backdrop photo could never reach the window edge.
- `crates/hst/src/play/main_menu/gauntlet.rs`: registers the new `tests_bleed` module.

## Test

`gauntlet::tests_bleed::gauntlet_backdrop_fills_the_window`: notched phones both ways, a 21:9 window with a Safe Area
margin; Setup, Ladder and doubles Ladder. The photo covers the window and is copied past the view. With no window, the
result is the view as before.

## Checked by --shot

- Setup on an 874×402 window with `HST_SAFE=62,0,62,21`: photo reaches every edge, no bare band.
- Ladder at 1680×720 (21:9): photo reaches every edge, no bare band.
- Shots are in `context/f111/b1032/` (scratch, not in git).

## Not verified / not 1:1

none (front-end, ours to design).

## Follow-up

Challenge and Daily Challenge call `arena::over_wall` with the plain view too and likely have the same band. Filed as a
follow-up task.
