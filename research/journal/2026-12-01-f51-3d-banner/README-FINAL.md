# F51: the ceremony's 3D Game, Set, Match! banner in Lilita One

## What changed

- The ceremony's 3D Game, Set, Match! model (the zoom-in before the end screen, i_gameset_00) now shows F39's crisp
  Lilita One banner in the same place, size and colours, instead of the disc's blurry 256x64 texture. Its dissolve
  layers are kept.
- Finding: the model has two 256x64 textures with the same silhouette: the coloured banner, and a white copy of its
  shape (alpha nearly identical, max difference 50/255 only at edges). Its materials, whose alpha the model's MTA
  animates, draw one or the other: the white layers flash and zoom in, then fade into the coloured banner.
- `crates/hst-play/src/play/match_stats/banner_art.rs`: draws a second image, `glow`, the banner's own coverage in
  white, redrawn at the screen's scale.
- `crates/hst-play/src/play/match_stats.rs` collects the model's materials at setup; in `banner_art.rs` a `Model`
  resource remembers each of the model's materials, the disc
  texture it drew and which picture it is. The `dress` system (after `redraw`) points the coloured layers at our
  banner and the white layers at the glow while the end-screen banner is ours (F52's `banner_ours`: not --original,
  no texture pack for it). Otherwise they go back to the disc's or the pack's textures. It re-touches the materials
  after each redraw so they see the new size.
- A texture pack that replaces either of the model's two pictures wins for the whole model: it keeps the pack's (and
  the disc's) pictures, never ours mixed with a pack's.
- The model's meshes, UVs, layer count and alpha animation are untouched.

## Checks

- `HST_STATS=4 --play` shots with no pack (scratch HST_DATA): `context/f51/glow.png` (crops at 4.4–5.6 s: white glow
  layers in our letter shapes zoom in, then the coloured banner), `context/f51/ab.png` (before: disc texture; after:
  crisp Lilita One in the same place, size and colours), `context/f51/grid.png` (6–13 s). With the scratch pack,
  `context/f51/pack8_c.png` shows the pack's picture on the model.
- New test `glow_is_the_banner_in_white`. `tools/check.sh -p hst-play match_stats`: 28 passed.
- Images are in `context/`, not in this journal.

## Not verified / not 1:1

- (a) The disc's glow texture is very slightly softer at the edges than its banner. Ours is exactly the banner's
  coverage.
- (b) The crisp images have no mip levels. When the model is small on screen the GPU minifies it without mips. No
  shimmer was seen in the shots, and the model is mostly drawn near its full size.
- (c) The letter shapes are Lilita One's, not the disc's (as in F39).
- No comparison against PCSX2. Presentation only has to look right (PLAN.md). The before/after shots are of our
  renderer.
