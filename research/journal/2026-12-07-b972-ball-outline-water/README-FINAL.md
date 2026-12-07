# B972 — ball outline vanished in front of water

## Bug

On court mods, the ball's outline ring (a camera-facing black disc drawn round the ball; its soft edge writes no depth)
disappeared when the ball was over water.

Cause: blended draws are sorted back to front by position plus a per-material offset. A court mod's pieces all sit at
the court's middle, and its water materials get a +5 m offset (to go after corals). So whenever the ball was more than
about 5 m beyond the court's middle (seen from the camera), the water drew after the outline and painted over its soft
edge. The same applies to any other blended court-mod piece (fences, glass, nets) when the ball is beyond the court's
middle.

## Fix

- `crates/hst-play/src/play/ball_shadow.rs`: both ball discs (the outline and the ground shadow) get a sort offset of
  1000 m (`AFTER_SCENERY`), so they always draw after all of the court's blended scenery, as the game draws the ball
  after the court.
- `crates/hst-base/src/court_mod.rs`: not changed. The water's own offset stays, so it still orders water after corals.

## Verification

Reproduced before the fix (main's code): `tools/shot.sh` on Laguna Beach Resort
(`--play --pads -,-,-,- --stage 11 --court 11 --court-mod-id gag_c04_resort`, `HST_WEATHER=0`), frames every 0.2 s via
`HST_KEYS`. A script found ball-coloured round blobs with water round them. Far-end serve, ball over the water behind
the far baseline: no dark ring.

- Mean brightness of a 4 px ring just outside the ball over that of the surroundings: 1.03 before (no ring), 0.88
  after the fix (far serve, ball over water behind the far baseline). A nearer lob's ring reads 0.77–0.86, and that
  lob showed a ring before too, since the ball was nearer than the water's sort point.
- Images (not committed): `context/b972/before_after.png` (left before, right after), `context/b972/pair.png` (top row
  before, bottom after).
- Disc court check: Wild West-style disc court (`--stage 3 --court 3`) after the fix looks as before
  (`context/b972/disc3/g.png`).

Reproduced: yes.

## Not verified / not 1:1

- The original's exact draw order of the ball discs relative to players' and effects' blended parts was not checked
  against the game. The discs now also draw after every unbiased blended draw (players' soft edges, hit effects, rain)
  even when those are nearer, so a ring could show over a nearer effect's or soft edge's pixels. Not seen in the shots
  taken. Rendering only has to look right (PLAN.md).
- Only Laguna Beach Resort was shot with the ball over water. The other mod courts with blended scenery (water on c03,
  c06, c07, c08, c13; fences and glass elsewhere) were not each shot. The fix covers them by construction (fixed
  offset, not per material).
- Match timing differs between runs (real-time shots), so before and after frames are similar moments, not the same
  frame.
