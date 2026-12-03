# B883 — Court sun direction: the shadows on Victor Mansion ran the wrong way

A user screenshot showed a grass court with a yellow net post and pavement on the right. The shadow of the net
and post was painted into the court and ran down-right. The players' shadows (B871) and the net's cast shadow
went up-left. They did not agree. B883 finds the cause and fixes the data.

## What was checked
- The user's screenshot is `context/notes/uploads/20261203-151957-image.png`.
- None of the 11 disc courts shows this. All 11 were shot with `tools/shot.sh`. Frames are in
  `context/b883/stages/sNN.png`, with a contact sheet at `context/b883/stages/sheet.png`.
- The court is the court mod "Victor Mansion Private Crt" (`gag_c08_castle`). It comes from Hot Shots Tennis:
  Get a Grip (PSP). It is not on the HST disc. So there is no PCSX2 shot to compare: the original HST never had
  this court.
- The original for this court is Get a Grip. Its players get only a blob shadow under their feet. B827's PPSSPP
  captures show this (`context/b827/shots/idle_060.05.png`, and the hub save-state thumbnail). So the court's
  painted (baked) shadow map is the only sun reference it gives.

## What was found
- Our sun code is right. A court mod's shadows fall along its manifest's `light.sun` (game space, Y down; see
  `court_mod.rs` setup). It is mapped to Bevy the same way as for disc courts.
- The exporter maps Get a Grip's `courtlight.csv` light and its geometry with the same axis map. So the light and
  the geometry agree with each other.
- The data is what disagrees. On c08, the `courtlight.csv` light points opposite to the court's baked shadow map,
  across the ground.
- A scratch copy with the sun's x and z negated made the players' shadows fall down-right, with the painted post
  shadow (`context/b883/stages/c08flipcrop.png`).
- Spot check on `gag_c06_canada`: our cast shadows already agree with Get a Grip's painted net shadow (compared
  with B827's PPSSPP shot). So this is not a general axis error.
- The other courts with baked shadow maps (c01, c03, c04, c05, c07, c15, c18) were not checked.

## Change
- opentennis-mods commit 5238191 (pushed), `tools/psp2gltf/export_getagrip_courts.py`:
  - New `SUN_TURNED = {8}`. For those courts, `light()` negates the light's x and z.
- Court 8 was re-exported (`export_getagrip_courts.py 8`). Only `light.sun` changed in its `mod.json`:
  `(0.4002, -0.7805, -0.4803)` -> `(-0.4002, -0.7805, 0.4803)`.
- `mod.json` `version` 2 -> 3, by hand (published-mod rule).
- The same sun also drives the mod's vertex lighting and the lens flare. So all of them now agree with the painted
  shadows. Side by side, the court looked the same apart from the shadow direction.
- No game code change. `crates/hst-base/src/shadow.rs`, `shadow/players.rs` and hst-sim `shade.rs` are untouched.
  The disc courts' sun was not in question.

## Check
- `context/b883/before.png`, `context/b883/after.png`, `context/b883/before-after.png`. Shadows High, `HST_WEATHER=0`,
  all-CPU doubles.
- After the change, the players' shadows and the posts' cast shadows go right and down-right, along the painted
  ones.

## Not verified / not 1:1
- No PCSX2 comparison is possible. The court is not in HST.
- Get a Grip itself was not run on court 8. Its players have blob shadows anyway, so it would show nothing about
  direction.
- The vertex lighting and the flare now come from the turned sun. So the lit sides of the court's models may differ
  from what Get a Grip's own light gives. Judged by eye only: it looks the same.
- Other Get a Grip courts were not checked. That is a follow-up task.
- Installed copies on other machines only get version 3 once the pack is re-uploaded to the mod store. That was not
  done here. This machine's install links to `out/mods`, so it already has the change.
