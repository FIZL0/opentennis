# B1023: still shot speed lines go under the props and players

## Summary

B1016 drew the still shot's speed lines over the whole 3D picture, so they crossed the net, the net posts, the umpire's
chair and the fence. The original draws them over the sky and the court floor only, and props and players stand in
front of them. Now the lines are drawn on the floor and sky meshes themselves, sorted after the court's blended draws
and before what stands on the court, so props in front hide them. The bug was reproduced before the change and is gone
after it.

## What the original does

Same capture as B1016 (replay 8, slot-5 save, ruins court). A pillar in front of the sky cuts the streaks off; the
streaks lie on the sky and the court floor and nowhere else.

## What changed

Code:

- `crates/hst-base/src/speed_lines.rs` and `speed_lines.wesl` (new): a material for every court floor and sky mesh (the
  hole model, the sky, the clouds, and the `_acc`, `_bg` pieces, i.e. the court look's hole, sky and background
  materials). The fan is computed per pixel from the pixel's place on the picture, with B1016's bands, peak, clear
  middle and ramp. The band pattern is a fixed hash in the shader.
- Sorting: the fan draws among the blended draws, after the hole's draws and its projected shadows, before everything
  that stands on the court. It is depth-tested, pulled a little towards the eye like the projected shadows, so opaque
  props and players in front hide it.
- Two draws per mesh: the first clears the scene's alpha on those pixels, the second adds the fan where the alpha is
  clear and sets it. Pixels covered by several floor or sky layers (decals, both hole draws of a batch) get the fan
  once. Nothing reads the scene image's alpha after the 3D draws, so this is safe.
- `crates/hst-play/src/play/replay_camera/speed_lines.rs`: works out the fan's middle each frame, spawns the pairs when
  the court's look arrives, keeps each pair on its part's mesh, place (after transform propagation, so a sky that
  follows the eye lines up) and shown state, and despawns them with the part.
- B1016's screen-space fan mesh stays only as the stand-in for a court with no known floor or sky meshes (a mod court).

## Tests (before / after)

- Bug task: reproduced yes.
- Before (main): streaks over the net, net posts, umpire's chair and fence. `context/b1023/before/s1a.png` and
  `context/b1023/before/s2a.png`.
- After: streaks only on the floor, sky and court backdrop. The hitter, racket, net posts and chair are clean.
  `context/b1023/after/s1a.png` and `context/b1023/after/s2a.png`. At 0.45 s (`s1c`) the lines are gone, as before.
- Pairs (git-ignored): `context/b1023/pairs/s1a_before_after.png`, `context/b1023/pairs/s2a_before_after.png`,
  `context/b1023/pairs/orig_vs_after.png` (the original is B1016's capture, `context/b1016/origv2/v18541.png`).
- Driver: `context/b1023/drive.sh`, B1016's driver (stage 1 all-CPU bot match, `HST_REPLAY_EVERY=1`), with a fix so
  its log watcher stops at the end of the run.
- Unit tests (`hst-base`, module `speed_lines`): the fan is added once over 1 to 3 layers by the blend sums; the sort
  order between the floor and what stands on it. Unit tests (`hst-play`, module `speed_lines`): B1016's three still
  pass.

## Not verified / not 1:1

- **Which pieces are floor and sky.** That is ours: every hole and backdrop model. The original's split of the hole model
  was not checked. On stage 1 the buildings, trees and fence that belong to those models get streaks. Whether the
  original streaks them on that court was not captured; its capture is the ruins court, where the pillars are clean.
- **Draw order with blended props.** Blended props and player parts (the net mesh, hair cards, effects) draw after the
  fan, so the floor's streaks show through the see-through net. That is what the original's draw order would give, but
  it was not checked against a capture.
- **Mod courts** keep B1016's lines over everything, since their floor and sky materials are not in the court look.
- **Far props.** Where a sky mesh is nearer than a far prop, the fan can land on that prop. Not seen.
- **Different point.** The compared frames are different courts and points.
- **Split view.** The split view's second camera would also get the court draws' lines if it were on during a still
  shot. Replays fill the screen, so this is not seen in play.
