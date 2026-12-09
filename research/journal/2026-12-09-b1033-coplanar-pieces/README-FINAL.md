# B1033 — court-mod fighting pieces: which one shows, from every camera, fast at load

Follow-up of B1026. Code: `crates/hst-base/src/court_mod/coplanar.rs`.

## Reproduced

Yes. Three new unit tests failed on main's code (log: `context/b1033/before.log`, git-ignored):

- `a_decal_listed_before_its_floor_stays_on_top`: main pushed the decal (piece 0) 2 cm down under the floor.
- `a_board_behind_the_near_baseline_goes_back_away_from_the_court`: board at z 13 (behind the near baseline, in front of the fixed match-camera eye at z 15). Main pushed it toward the court (-z), so a far-end camera saw the earlier piece.
- `a_big_flat_floor_loads_quickly`: an 80 000-triangle flat floor plus a small decal took 8.26 s (debug build), limit 2 s.

After the fix all 8 coplanar tests pass (`context/b1033/after.log`).

## Fix

- **Which piece shows:** no longer file order. The piece with less of itself in that plane (triangle area in the plane's bucket and its neighbours, not the whole mesh) shows: a decal wins over its floor even when its mesh also holds a big wall. Equal: the later piece in the file. A first try also put cut-out (alpha mask) pieces first; the spec review pointed out that buries a solid decal on a see-through floor, so it was dropped.
- **Push direction:** away from a point in the middle of the court's air (game 0,-2,0, up is -y), instead of the fixed match-camera eye. Every camera is on that side of a wall, floor or roof. A plane passing within 1 m of that point (the net's) still goes back away from the near-end match camera.
- **Speed:** triangles are bucketed by snapped plane (normal in 1/16 steps, distance in 4 mm steps, neighbouring buckets checked) and by piece. A triangle is only compared with triangles of other pieces that show over it, after a quick bounding-box test. One big floor alone does no pair checks at all.

## HST_MODS check

Run on opentennis-mods `out/mods` (16 court mods, release build):

- `no_court_mod_piece_fights_once_pushed` passes.
- The same 18 court/gimmick files have fighting pieces as before.
- Slowest file before: main `gag_c08_castle/court.glb` at 215 ms (12 915 triangles). Now the slowest is `gag_c06_canada/court.glb` at 47 ms (5 955 triangles).
- The test now prints the slowest file.

## Not verified / not 1:1

- Not looked at in the game with a court mod on screen (no screenshots). The run was unattended; the unit tests and the HST_MODS check prove the geometry only.
- Which piece Get a Grip itself showed is unknown (B1026), so the smaller-in-the-plane / later rule is our choice.
- A piece lying in the net's plane is still pushed one fixed way (away from the near-end match camera), so a far-end or replay camera can see the hidden piece there. Pushing geometry cannot be right from both sides of one plane.
- Two big coplanar meshes of different pieces over each other are still compared pair by pair (bounding boxes cut most of it). None of the 16 court mods needs more than 50 ms.
- Not 1:1 rule: this is presentation/rendering, which only has to look right.
