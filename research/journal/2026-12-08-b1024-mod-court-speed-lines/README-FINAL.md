# B1024: mod court still shot speed lines go under the props and players

## Summary

B1016's stand-in fan covered the whole 3D picture on a mod court, so its streaks crossed the players, the castle walls,
the urns and the net. B1023 fixed this for disc courts by laying the lines on the floor and sky meshes. A mod's
`court.glb` holds floor and props in one mesh, so a mod court now gets its own floor-only copy of each mesh to lay the
lines on. The bug was reproduced before the change and is gone after it.

## What changed

Code:

- `crates/hst-base/src/court_mod.rs`: a new component `SpeedLinesFloor(Handle<Mesh>)` on each court mod draw that has
  floor or sky. For `sky.glb` meshes, panoramas (the distant-view ring beyond 100 m) and blended ground pieces it is
  the whole mesh. Otherwise it is a copy of the mesh with only its floor triangles: faces lying flat (normal at least
  45 degrees up) with every corner within 0.5 m of the court's level, in game space. Skinned meshes and `@add`/`@sub`
  light pools and rays get none.
- `crates/hst-play/src/play/replay_camera/speed_lines.rs`: `lay_on_court` also draws the fan pair on every part that
  has a `SpeedLinesFloor`, using that floor mesh in place of the part's mesh. With those draws present, B1016's
  screen-space fan stays hidden on mod courts, as it is on disc courts.

## Tests (before / after)

- Bug task: reproduced yes.
- Before (main's build): castle court mod (`gag_c08_castle`), all-CPU match, replay on every point. Streaks over the
  player, the castle walls, the urns and the net. `context/b1024/before/s1a.png` and `context/b1024/before/s2a.png`.
- After: streaks only on the grass and the sky. Trees, towers, urns, the umpire and the player are clean.
  `context/b1024/after/s1a.png` and `context/b1024/after/s2a.png`.
- Driver: `context/b1024/drive.sh OUTDIR hst-before|hst-after COURTMOD` (B1023's driver with `--court-mod`; the
  binaries are saved beside it). Everything under `context/` is git-ignored.
- Unit tests (`hst-base`, `court_mod`): `the_speed_lines_lie_on_a_court_mesh_floor_only` (a floor, pillar and raised
  stand mesh keeps only the floor; an all-floor mesh keeps the whole mesh; a props-only mesh gets none; node matrices
  are counted). `every_court_mod_has_floor_for_the_speed_lines` (with `HST_MODS`: all 16 court mods have floor under
  mid-court). Unit tests (`hst-play`, `speed_lines`): B1016's three still pass.

## Not verified / not 1:1

- **"Floor" is our rule.** The original has no mod courts. Ground lying lower or higher than the court level (a sunken
  surround, hills outside the panorama ring) gets no streaks. Raised flat tops (stand roofs, wall tops) stay clean.
  Only the castle court was checked by eye; the other 15 were checked only by the floor test.
- **Animated and light pieces.** Skinned (animated) pieces and light pools or rays never get streaks.
- **Draw order.** The same caveats as B1023 apply: blended props draw over the fan, and split view is not checked.
