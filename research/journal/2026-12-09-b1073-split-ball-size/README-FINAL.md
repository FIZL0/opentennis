# B1073 Split screen draws the ball at the wrong size

Bug (user 2026-12-09, `context/notes/uploads/20261209-163443-image.png`): in split screen, one half's ball was drawn
several times too big, and the other half seemed to show the shadow with no ball above it.

Cause: `crates/hst-play/src/play/ball_shadow.rs`, `place` gave the one ball model a single scale for both halves, "the
larger size either needs". The ball grows with view depth so it keeps a least on-screen size
(`hst_sim::shade::ball_scale`), so the far half's large size was also drawn in the near half. The shadow also faced and
stretched towards the shared match camera's eye, not each half's.

Fix: the main half's ball gets its size from its own camera. The ball's draws (and the shadow's) become
`twin_view` `Billboard::TURNED`. The second half's copies are posed in the ball entity's space: the ball scaled by
(second-half size / main size), and the shadow re-turned and re-stretched to the second half's eye. The outline also
uses each half's own ball size.

## Reproduced

Yes.

- Before: `context/b1073/run2/a.png` (crop `context/b1073/run2/a-both.png`). The serve toss in the server's half is a
  big yellow disc in front of the net.
- After: `context/b1073/run5/s1.png`. Side by side in `context/b1073/cmp.png` (top before, bottom after).
- Command: `HST_WEATHER=0 HST_SPLIT2=on HST_KEYS="3:KeyK 3.7:KeyK 4.3:shot=…" tools/shot.sh OUT --play --stage 1
  --court 1 --chars 0,1,2,3 --pads k,-,k,-` (doubles, a human on each team, 1P serves by key).

## Test

`play::ball_shadow::tests::each_half_sizes_the_ball_by_its_own_camera` (ISO fixture). With a near main camera and a far
second eye, the main half's ball has the scale its own eye gives (`ball_scale` from that eye's depth and lens: what a
full-screen view from that eye draws). The second half's copies have the far eye's size.

On the old `place` code it fails: the main half is 5.07 where its own eye gives 2.0. With the fix it passes.

Gotcha: in the bare test app, mesh entities have no `Visibility` (the render plugins add it), and `twin_view` only copies
draws that have one, so the test inserts it.

## Not verified / not 1:1

- The "ball missing above its shadow" half from the user's screenshot did not show in my captures. The ball showed in
  both halves before and after. The likely cause is the shadow and outline facing the shared camera rather than each
  half's, which is now per half, but that is not confirmed.
- Only the serve toss was captured in flight. My scripted serve faulted, so there is no rally capture. The test covers
  any ball position.
- No pixel comparison against a full-screen shot from the same eye: a split half's eye and lens are not any full-screen
  camera's. The test compares sizes numerically with what the full-screen rule gives from that eye.
- Rendering only has to look right (PLAN.md), and split screen is not in the original, so there is no original
  comparison.
