# B884 — Court suns vs painted shadows: the other Get a Grip courts

B883 found that Victor Mansion's manifest sun ran against the court's painted (baked) shadow map, and turned it.
B884 checks the other Get a Grip courts that have a baked shadow map, to see whether any has the same fault.
Two of seven did: c03 and c04. Both are fixed in the data. No game code changed.

## Background
- The manifest `light.sun` points toward the light in game space (Y down). HST casts the players' and props'
  shadows along -sun (`court_mod.rs` clamps the elevation to at least 50°).
- Get a Grip draws only blob shadows under the players. So a wrong light never showed in the original. The
  court's painted shadow map is the only sun reference it gives.

## Method
- Scratch script (scratchpad, not committed) rasterised each `court.glb`'s `@sub` second pass (the baked shadow
  map over the ground) top-down in game space: x right, z down, 4 cm/px. Each tall object's foot gets a dot, and a
  red line runs to where the manifest sun would put its shadow tip (foot + h·light_xz/light_y). A second view
  tints the footprints of geometry above 1.5 m.
- Maps: `context/b884/maps/<court>.png` and `context/b884/maps/<court>_foot.png`.
- In-game: HST_EYE top-down views from 12 m (image-left = game +x, image-down = +z) at Shadows High, Off/High
  overlays and as-is/turned A/B copies. Files are in `context/b884/{net,top2,ab,pl}/`.
- The baked map decided it. Objects and their painted shadows sit in the same space, so it can't be fooled by a
  mirror. The in-game shots were supporting evidence only: player shadows are short at these high suns and on dark
  or rough ground, and real-time frames differ between runs.
- The umpire's cast shadow doesn't follow the mod sun (same with either sun), so it was not used.

## Verdicts (shadow direction as game-space xz)
- **c01 Yamate: agrees.** The lollipop lamp posts' predicted shadows lie on the painted ones, toward +x. No change.
- **c03 Sunflower Village: opposite.** The farmhouse roof eaves cover x 9.9–24.2, z −30…−1.8, 3.7 m up. The painted
  shadow covers x 7.6–22.8 and reaches about 2 m past the eaves toward −x/+z, stopping short of the +x eave. The old
  sun threw shadows toward +x/−z. A bench's painted shadow is on its −x side too. Some small painted blobs near
  x ≈ −8 couldn't be tied to an object, so they were ignored.
  - Fix: court added to `SUN_TURNED` (x and z negated). Sun went from (−0.2997, −0.909, 0.2897) to
    (0.2997, −0.909, −0.2897). `mod.json` version 3 → 4.
- **c04 Laguna Beach Resort: neither the old sun nor its half turn.** The 6.6 m palm (foot −7.86, 1.04) has a painted
  canopy shadow about (+6, −5.9) from its crown. The other palm streaks run toward +x/−z, direction (0.85, −0.52),
  and the umbrella blobs sit slightly −z of their canopies. The old sun gave (+0.78, +0.38) per metre of height,
  about 80° off. A half turn would make it worse.
  - Fix: new set `SUN_ALONG_FLIPPED = {4}`, which negates only z. Sun went from (−0.5871, −0.7563, −0.2886) to
    (−0.5871, −0.7563, 0.2886). Shadows now fall (+0.78, −0.38) per m, about 20° from the palm canopy's offset.
    `mod.json` version 2 → 3.
- **c05 Street: agrees.** The elevated railway truss's painted band and the stair tower's shadow both fall +z of the
  structure. HST's lamp-arm shadow falls the same way (old sun shadow direction (−0.32, +0.27) per m). No change.
- **c07 Amusement park: agrees.** The castle (x −40…−20, z 19…51, 20 m tall) has its painted shadow on its +x/−z
  side, toward the court: matches (+0.36, −0.29). The Ferris wheel's painted shadow has no model in the mod. The
  cafe/shop block's edges are mixed by a metre or two. No change.
- **c15 Ooedo: agrees.** The shelters (x 7.7–13.4, roofs 3.5 m) have painted shadows running out toward +x. The small
  hut at x −8.7…−6.3, z ≈ 0 has its painted shadow about 2–3 m toward +z; manifest (+0.43, +0.51). The tree shadows
  have no tree models. No change.
- **c18 China (temple): agrees.** The temple (x 21–50, 15–20 m tall) has a painted shadow reaching x ≈ 6.4, about
  15 m toward −x. Matches (−0.90, +0.23). No change.

## Changes
- `~/repos/opentennis-mods` (public mods repo), commit 95dbdfd, `tools/psp2gltf/export_getagrip_courts.py`:
  `SUN_TURNED = {3, 8}` and the new `SUN_ALONG_FLIPPED = {4}`.
- Re-exported with `export_getagrip_courts.py 3` and `… 4`. Only `light.sun` changed in their `mod.json`.
- Versions bumped by hand: c03 to 4, c04 to 3. `out/` is git-ignored.
- No change in `crates/`. The disc courts' sun was not in question.

## Check
- `context/b884/fix/`:
  - `<court>_sbs_{m3,m5,top}.png`: before | after, Shadows High.
  - `<court>_map_sbs.png`: baked map with predicted shadows, before | after.
  - `<court>_moved_top.png`: the lighting that changed. On c04 the pots' +z faces are now lit and the −z faces dark.
  - `<court>_zoom_*.png`: close crops.

## Not verified / not 1:1
- No comparison with the original game: Get a Grip has only blob shadows, so its art is the only reference, and HST
  here is our own renderer.
- Judged by eye from the baked maps. Player shadows at these high suns are barely visible in the match camera.
- The c04 fix is about 20° off the palm's painted shadow, not exact. Painted art isn't one consistent light (c07's
  cafe edges, c03's small blobs).
- Elevation not changed. HST clamps shadows to at least 50° anyway.
- The fill light (where present) was left as exported.
- The umpire's cast shadow ignores the mod sun. It is unchanged, and outside this task.
- The re-exported mods were not re-uploaded to the store or published here. Same as B883.
