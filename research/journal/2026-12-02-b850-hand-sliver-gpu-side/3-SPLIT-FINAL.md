# B850 (3) Split into B850a and B850b

On 2026-12-03 the user decided what to do after the fourth report (B714, B830, B830a, B850). The latest came after
quitting a Challenge match. The user's screenshot (`context/notes/uploads/20261203-221316-image.png`, scratch, not in
git) shows the whole hand pink but lit and shaded, with its parts pulled apart. So it is not a sliver. The skinning
and the texture are both wrong.

The `hst-log.txt` uploaded with it (`context/notes/uploads/20261203-221316-hst-log.txt`) is from a `--shot` run (window
title "Hot Shots Tennis (shot)"), not from the user's session. It holds nothing about the fault.

## Decision

Stop patching the skinned hand. B850 is now only the parent. The work moved to two tasks.

- B850a: a new 3D menu hand, built cleanly from scratch and still 3D. The user turned down a 2D sprite. It has its own
  mesh, material and textures, shared with nothing, built fresh for the menu and again on each return from a match.
  Posing is as simple as possible: a baked fixed pose if the animation allows it, not live skinning. With one player in
  the menu the hand is untinted. Player colours are used only when several players share the menu.
  Checks: a `--shot` of the menu after quitting a Challenge match, and a test that the hand image is the same after a
  match.
- B850b: a per-match debug report, one file kept per match. It holds the mode, characters, court, how and when the
  match ended, graphics settings, GPU and driver, mods, and the menu hand's state on return. Also a per-launch game
  log, so a `--shot` run can't overwrite a player's `hst-log.txt`.

## Notes for B850a

Read from `crates/hst/src/play/main_menu/cursor.rs` this session.

- Today's hand is the disc's skinned `menu/3d/cursor` model, built by `crate::effects::model`.
- `effects::pose` poses it every frame from `cursor.ani`.
- Its camera draws on render layer 8 into a 768×384 image.
- Every hand quad on every page shows that image: `Tex::Cursor` in the main menu's `render.rs`, `Tex::Hand` in
  `play/menu.rs`, and the end screen through `match_stats::next::Pointer`.
- B830's `restore` re-marks the hand's materials, images, meshes and skins as changed when a page opens. It did not
  stop the fault.

## Tried and dropped

The original's 2D pause hand sprite `hsm_yubi` (in the disc's INPANE archive) was tried as a stand-in. The dump was
stopped before it finished. The user then asked for a 3D hand, so the sprite is not used.

## Not verified / not 1:1

- Not reproduced this session. No code changed.
- The menu is ours to design, so there is no 1:1 question.
