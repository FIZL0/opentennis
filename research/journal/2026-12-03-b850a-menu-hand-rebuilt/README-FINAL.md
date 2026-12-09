# B850a — menu hand rebuilt cleanly from scratch (pink/mis-posed hand after a quit: fix by rebuild, cause still not reproduced)

State: done. The hand is rebuilt cleanly each time a menu starts. The original cause was never reproduced, so this is a fix by removing the moving parts, not a proven one.

## Task

The menu hand turned pink and came apart after quitting a match. This is the 4th report (B714, B830, B830a, B850), the latest after a Challenge match. Earlier main-world causes were ruled out (the menu builds a new hand after every match). The suspicion moved to the GPU side: per-draw data (skinning and material slots) for the skinned hand.

Since it could not be reproduced, the user chose to rebuild the hand cleanly instead. B850 was split: this part is the new hand (B850a), and the per-match debug report is B850b.

## What changed

File: `crates/hst/src/play/main_menu/cursor.rs`.

- The hand is still 3D, built from the disc's menu hand model.
- At menu start, the model's pose on the first frame of its animation is worked out once on the CPU. Each vertex is moved by its weighted joints, and normals are turned the same way. The result is plain meshes, one per material.
- No skinning, no joints, no morphs, no per-frame posing.
- Each part gets its own new mesh, its own material, and its own copy of its texture, decoded straight from the disc. It does not go through the texture-pack or upscaler path, which can swap images later.
- The hand is built fresh each time a menu starts. That includes each return from a match, since the mode switch drops everything.
- Same camera, light, render layer, image size and framing as before.

Removed:

- The wag animation. The hand now holds still, at the frame-0 pose that the original holds while the cursor moves.
- B830's look-reset on page open (`restore`, `follow_page`). One line in `main_menu.rs` scheduled it, and that line is gone.
- The "ambient layer" flag. It only existed because the wag looped. Menus can now drop to the calm frame rate with the hand on screen.

Untinted: every menu and the pause menu already draw the hand's quad white. The hand has no player colour. There is no multi-player coloured hand today, so nothing was added for that.

## Tests

File: `crates/hst/src/play/main_menu/cursor_tests.rs`. They need the user's ISO.

- `hand_is_fixed_plain_meshes_of_its_own`: nothing is skinned or morphed; no mesh, material or texture is shared between parts; every point is inside the camera's view, with the fingertip at the right and at mid height; nothing changes over 120 frames.
- `hand_after_a_match_is_rebuilt_unchanged`: menu, then a match with its own pause hand and the intro banner. Quit by the real mode switch 30 frames into the banner, then back to the menu. The old hand is gone. The new hand's turn, part placements, vertex data, materials and texture pixels equal those of a fresh app that never ran a match.

Both pass in about 0.5 s.

## Live check

Release build, run offline (`unshare --net`), with a fresh data folder. A hidden `--shot` window was driven by `HST_KEYS`. Shots are in `context/b850a/run1/` (scratch, not in git).

- Challenge page hand, before any match: normal.
- Challenge No. 1 vs Ashley: started, paused, then Quit without Saving after about 12 s. Back on the Challenge page, the hand crop is pixel-identical to before (ImageMagick AE 0). A clean white glove.
- Second round: Challenge No. 2 vs Jun, quit about 3 s after the match came up. Clean hand again.
- The match's pause-menu hand also looked normal.

## Not verified / not 1:1

- The original cause was never reproduced. The fix cannot be proven against the user's exact session. It removes the moving parts that the fault could live in: skinning, shared assets, texture swaps and per-frame posing.
- The test "hand image unchanged" compares everything the image is drawn from, not rendered pixels, since tests run without a GPU. The rendered before/after comparison was done live only.
- The wag is gone. Menus are ours to design, and the user allowed a fixed pose.
- The hand's texture is always the disc's, never an upscaled or texture-pack one.
- Player colours for several players: not added, since no such feature exists.
