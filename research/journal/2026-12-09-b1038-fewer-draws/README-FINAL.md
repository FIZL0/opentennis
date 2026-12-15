# B1038 — effect parts hide with their effect, Court Life off thins the clouds, HUD composite early-out (FINAL)

Task from R23 (MonkeyX's PortMaster patches): fewer-draws (3, morph half and clouds half) and post-filters (10, part
a). See `research/journal/2026-12-09-r23-portmaster-patches/README-FINAL.md` §3 and §10 for the reasoning.

## What changed
- `crates/hst-base/src/effects.rs` `model`: morphed effect parts no longer get `Visibility::Visible`. They used to be
  always drawn, collapsed to a point while hidden (B253's cure); now they inherit the effect's visibility like the other parts.
  `cpu_morph` removes the mesh's morph targets on every platform, so Bevy has no morph descriptor to build late, which
  was the B253 cause. The `Collapse` holder and `collapse_hidden` stay (`play.rs` registers it and other tasks edit
  `play.rs`); they are now redundant but harmless.
- `crates/hst/src/main.rs` `clouds()`: with Court Life off (`Graphics.scenery` false) only every third cloud of the
  sky's list is drawn (`cloud_kept`: index % 3 == 0; 48 → 16 clouds, two draws each). The others stay in the list and
  keep drifting (sim ticks untouched, no RNG change), set to `Visibility::Hidden` only, so toggling Court Life
  mid-match shows them again in place. Not the patch's `step_by(3)` on the list.
- `crates/hst-base/src/hud_gamma.wesl`: where the HUD alpha is 0 the composite returns the scene as is (`dec(b)`),
  skipping the encode. With `a = 0` the old blend gave `enc(0)*0 + b*1 = b` exactly, so the output is identical.
- Test: `court_life_off_draws_a_third_of_the_clouds` (hst).

## Checked
- **Impact flash (B253)**: `HST_CLIP=420` frame clip (1/60 s clock) of a bot singles match on court 1
  (`HST_WEATHER_SEED=1234 HST_SIZE='640 360' tools/shot.sh … --play --singles --court 1 --pads -,-,-,- --shot-at 0`),
  main build against this build. The new run's loading took 23 frames longer, so frames were aligned N ↔ N+23.
  Below the top 160 px (where tree and plant sway differs between runs), 215 of 297 frames (100–396) are
  pixel-identical and the rest differ by under 1 pixel (ImageMagick AE ≤ 0.52). The serve impact frames 238–262 (first
  impact frame 241: compact starburst at the ball, no full-size disc) are identical. The HUD (scores, speed pop-up) is
  in those frames, so the HUD looks the same with the shader early-out, and it is kept.
- **Court Life A/B**: `--play --singles --court 2` with `HST_EYE=0,-2,40,0,-0.6,-0.8,0,0.8,-0.6,1.0` (looking up at the
  beach sky), Court Life on against off, shot at 8 s. The small low clouds near the horizon thin out with Court Life
  off; the big sky-dome clouds are the skybox and stay.
  Before: the main build with Court Life off (`main_off.png`) draws every cloud, matching this build's Court Life on
  shot (ImageMagick AE 442 px at 3 % fuzz, the rest is sway and glare).
- Captures: `context/b1038/` (`impact_before_after.png`, `aligned*.txt`, `pon.png`, `poff.png`, `pcrop.png`,
  `pdiff.png`, `main_off.png`).

## Not verified / not 1:1
- Court Life off's cloud thinning is our own addition (a graphics setting), not in the original. With Court Life on
  (the default) nothing changes.
- Only the serve impact of one match was compared frame by frame. Other morphed effects (landing marks, umpire calls,
  menu banners) were not shot one by one, but they share the same code path, and the whole 300-frame window (including
  a rally hit and landing marks) matched.
- No frame-time measurement on a handheld, which is the reason for the patch (fewer draws on Mali). Desktop gain is
  negligible.
- The sun-glare/persistence pass made a faint radial difference in the on/off sky shots. That is timing, unrelated to
  this task.
