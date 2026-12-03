# B879: players' sharp shadows on court mods

Problem: on High, a court mod got the sun map's soft player shadow, not the sharp per-player one (B871). B878 made the fallback work, but the sharp shadow is drawn only on the disc court's ground triangles, which a court mod doesn't draw.

What changed:
- `crates/hst-base/src/court_mod.rs`: `ground(c, singles)` returns court.glb's triangles in the layout court's game space. It uses the same walk as `solid`, now shared through a private `triangles` that also reports whether each primitive is blended. Blended triangles whose middle lies on an opaque flat triangle within 5 cm are dropped (decals and painted lines over the court; drawing the multiply shadow on both layers would darken twice). Blended floors with nothing opaque under them stay, e.g. Get a Grip's Shadows court (gag_c17_shadows), whose baseline ground is only blended pieces.
- `crates/hst-base/src/shadow/players.rs`: `spawn_ground_tris(commands, root, tris)` keeps triangles lying flat (normal at least 45 degrees up, either winding) that reach into the existing GROUND box (±16 m x, ±2.5 m up, ±24 m z), and inserts them as the players' shadow ground under the game-space root, replacing the hidden layout court's ground.
- court_mod setup (PostStartup) calls it after the layout court's ground was set in Startup. With no such triangles, the B878 sun-map fallback remains.
- Darkening stays the layout court's hole shadow strength, as the court mod's own materials take via `keep`.

Tests:
- `shadow::players::tests::a_court_mod_ground_keeps_the_flat_triangles_around_the_court` (synthetic).
- `court_mod::tests::every_court_mod_has_ground_for_the_player_shadows` (with HST_MODS set to the mods repo's out/mods): all 16 court mods have ground under the court centre and both baselines. The first version used opaque triangles only and failed on gag_c17_shadows at both baselines, which is why blended floors are kept.

Visual check (`tools/shot.sh`, gag_c03_denen, `--shadows high` vs `low`, HST_WEATHER=0, `--shot-at 25`): High shows sharp-edged player shadows at the feet on the mod's dirt and lines; Low shows the soft sun-map one. gag_c17_shadows on High: no artifacts, but that shot was a cutaway with the shadow small under the overhead light. Screenshots are in `context/b879/` (not in git).

## Not verified / not 1:1
- Court mods aren't in the original game, so there is nothing to compare against. Checked by eye only.
- Two overlapping opaque coplanar ground pieces would still darken twice. No installed court mod's tests show it; not checked per court by eye.
- Blended decals only partly over opaque ground are judged by their middle, so an edge can get a doubled or missing shadow strip.
- Animated court.glb pieces: the ground is taken at rest.
- Flat raised surfaces inside the box (benches, steps) take the shadow too, along the sun, because the projection has no depth test against the player.
- Only gag_c03 and gag_c17 were looked at by eye, out of the 16.
