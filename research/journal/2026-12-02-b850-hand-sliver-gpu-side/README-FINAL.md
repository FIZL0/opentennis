# B850 Menu hand pink sliver after an early match quit: GPU side

The menu's 3D cursor hand (`menu/3d/cursor`, render layer 8, its own Camera3d drawing into a 768×384 image) showed a
pink sliver after a match was quit early. B830 and B830a ruled out every main-world cause: the menu builds a new hand
after every match (test `hand_after_a_match_quit_during_its_intro_is_a_fresh_one` in
`crates/hst/src/play/main_menu/cursor_tests.rs`). B850 checked the GPU state that the mode switch keeps: skin buffers,
mesh slabs and uploaded textures, with the renderer on.

Status: blocked until the sliver can be reproduced. Nothing changed in code.

## Capture (renderer on, offline)

Run under `unshare --net` with a fresh HST_DATA, HST_INTRO=1, and per-frame `shot=` steps through HST_KEYS. Captures
are in `context/b850/run1/` (scratch, not in git).

- Doubles daily at tier 1, quit with Pause, then Quit, then Save and Quit, about 3 s after the match screen came up (after the intro, which ran under the loading cover).
- Back on the Daily page, the hand appears one frame after the page and is normal in all 400 frames.
- Page walk (ArrowUp ×6, Tab ×2, ArrowDown, Escape to the main menu, Choose, ArrowDown ×4; 375 frames): no sliver.
- Not reproduced, as in B830 and B830a.
- Quitting during the court flyover was not achieved. With HST_INTRO=1 the flyover had already ended under the
  loading cover by the time the pause menu could be opened. No other way in was tried (a slower load, another mode):
  the brief's exact condition is still untested.

## Hypothesis tested and refuted

After a mode switch, a hand part with `NoFrustumCulling` has its mesh asset rewritten in place. That is the CPU morph
(`morph_on_cpu`), the cursor's restore, or the mode switch's hold-empty restore. The part moves in the vertex slab, but
its render instance is not re-extracted: Bevy re-extracts on entity changes (Aabb, transform, visibility), not on
mesh-asset edits, and `NoFrustumCulling` skips the Aabb refresh. The baked first-vertex index would then go stale, and
the part would draw another mesh's vertices.

Result: refuted.

- A standalone Bevy 0.20 probe (`research/b850_probe_stale_slab.rs`; `cargo run --release -p hst-base --example` after copying it into
  `crates/hst-base/examples/`, arg `cull` or `nocull`) grows a mesh so it moves
  from slab range 0..6 to 12..24. With and without `NoFrustumCulling` it draws correctly at once. Magenta pixels in a 64×64 target:
  512 before (two small corner quads, as expected), 4096 after (the grown whole-view mesh, as expected; stale would be 512).
- This is Bevy alone, not the game's mode switch: the in-game slab layout after a quit was not dumped.
- Reason: the draw's base vertex comes from the mesh allocator every frame when the indirect parameters are built, not
  from the instance's baked value.
- The hand's morphs run on the CPU (CpuMorph), so no GPU morph descriptor is involved. The cursor's restore marks its
  skin changed, which re-extracts the skin.

## Not verified / not 1:1

- No quit mid-flyover: the intro ran under the loading cover.
- The skin-buffer offset allocator and the texture re-upload paths were read, not probed: no in-game hook dumps them, and without a repro there was no frame to compare.
- One machine and one GPU driver only (Vulkan, desktop). The original report may have come from another backend, for
  example phone/Metal.
- Culling forced off during the match intro (hst-base `cull.rs`) and switched back while the menu starts in slices:
  read only. It resyncs in the first PostUpdate, before the hand is drawn.
- No 1:1 question: the menu is ours to design.

## What unblocks

A capture or screenshot from the user that shows the sliver, with platform, renderer and settings. Or steps that
reproduce it: which mode, when the quit happens, and which page. Then capture per frame from that point.
