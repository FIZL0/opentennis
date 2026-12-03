# B871: players' shadows on High are sharp

Problem: on High, each player's shadow was a soft blurry blob (user, 2026-12-03). The players were in Bevy's sun shadow map (2048 texels, two cascades out to 120 m). A player covered only a few texels there, and the PCF filter blurred them. The PS2 draws each player's shadow from its own texture, rendered along the light and projected onto the ground.

What changed:
- `crates/hst-base/src/shadow/players.rs` and `players.wesl` (new): per player, an orthographic camera looks along the sun. It is refitted every frame (PostUpdate, after transform propagation, before frusta) to the player's joints plus the boxes of its rigid parts (racket), with 0.3 m padding and 8 m depth. It draws only that player, on its own render layer (32–35), into a 512² Rgba8 picture cleared to alpha 0. The rect size goes into the camera's transform scale on a unit ortho square: a Projection change only reaches the camera matrix after this frame's transforms, because CameraUpdateSystems runs before transform propagation.
- Ground: the hole's receiver triangles inside a box around the court (±16 m x, ±24 m z, ±2.5 m y, game space), taken from the props' receiver pass (`shade::receiver_tris` with box planes). Each player is drawn once with a material that maps world position to the picture's (u, v). A texel is in or out (alpha > 1/16), then one texel of bilinear filter, so the edge is hard. Blend is multiply, 1 − darken × coverage, where darken is the hole's shadow strength (S, weather included), as in `shadow/projected.rs`.
- `crates/hst-base/src/shadow.rs` and `shadow/projected.rs`: hooks for the new systems. `projected.rs` calls `spawn_ground`.
- `crates/hst-play/src/play.rs`: one line tags each match player's figure with `shadow::players::OwnShadow`.
- A court with no ground for the draws (no shade frame or sun) keeps the players in the sun map on every setting.
- On High and Original, player meshes get `NotShadowCaster` (only the ones we set, and marked, are given back). On Low (phone and Low presets) the cameras are inactive and the draws hidden, so players stay in the sun map and the phone preset's frame is unchanged.
- Tests in `shadow::players`: `picture_lies_under_the_player_along_the_sun` (uv against the camera view; a shadow cast along the sun lands on the same uv) and `systems_run_together` (query conflicts).

Checked by eye on court 10, all-CPU doubles:
- High: `context/b871/run3/high.png` (rally) and `high-serve.png` (serve). Crisp silhouette with legs and racket, attached at the feet, same direction as the props' shadows and the original's.
- Original mode: `context/b871/run3/orig.png`.
- Low: `context/b871/run2/low.png` (still the old blob, as intended).
- Original PCSX2: `context/b871/ps2/rally3.png`. The original's shadow is a recognisable silhouette but a bit softer, since its texture is low resolution. Ours is sharper, as the task asked.

## Not verified / not 1:1
- Phone frame rate not measured on a phone. Low takes none of the new path (cameras off, draws hidden), so it is unchanged by construction. High's added cost (one small render pass per player and one ground draw per player) is not benchmarked.
- The original's player shadow texture size, filter and exact softness are not measured. Matched by eye only (render rule: it must look right). Ours is crisper than the PS2's.
- Coverage comes from the player's drawn alpha. A part drawn almost fully transparent (alpha ≤ 1/16) casts nothing.
- Ground beyond ±16 m (x) or ±24 m (z) of the court centre gets no player shadow. Players don't go there.
- Overlapping shadows of two players darken twice (multiply), since each PS2 texture is drawn separately. This is assumed, not checked against the original.
- `--shot` runs sometimes log "Unknown window for screenshot" and write nothing. Retrying works. Unrelated to this change.
