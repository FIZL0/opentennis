# F63: the cut-away dissolve (K14 option A)

What landed:
- Between points, the court view dissolves into the close-up of the player who decided the point, and the close-up dissolves back into the court at the next serve. Each is a plain alpha blend over 14 ticks (about 1/4 s). No blur, no zoom, no dip to black.
- Code: `crates/hst-play/src/play/cutaway_dissolve.rs` holds the logic, the render rig and unit tests. `crates/hst-base/src/dissolve.rs` + `dissolve.wesl` hold the composite material: the outgoing picture is laid over the scene at a weight, on encoded values as the GS blends. Small hooks:
  - `hud_gamma::scene_image`
  - the score panel (`panel.rs`) multiplies its alpha by the court's share
  - the score pop-up (`popups.rs`) multiplies its alpha by the shot's share
  - the material is registered in `hst/src/main.rs`
- How it draws:
  - Out of the court: a second camera draws the court into an image of its own. It follows a copy of the match camera, stepped on each tick the way the match steps it, so the court keeps moving under the incoming close-up. A full-screen quad lays that image over the scene, its weight falling from 1 to 0.
  - Back to the court: the close-up's last frame is held and fades out over the court. While a shot is on screen during the post-point phase, a cheap pass copies each frame of the scene into the image, and it stops at the serve. The original's frames (`context/k-blurfade/orig/point_in`) show the same thing: the close-up's player stands still while the court fades in. Drawing the shot on is impossible anyway, because the serve has already moved the player to his spot.
  - The score board fades in with the court, as in the original's point_in frames. The score pop-up fades with the shot while a dissolve overlaps it; in the original it has already faded out by itself before the cut.
- Presentation only: nothing is written to the match, its random numbers or its timing. The copy of the match camera is stepped on a value of its own.
- Pipelines warm up behind the loading screen: the rig's cameras draw while `Loading.built` is set, at weight 0.
- Checked by eye. Frame clips from our build (`HST_CLIP`) are in `context/f63/run5` and `run6`, with contact sheets in `context/f63/*.png`. The original's frames are in `context/k-blurfade/orig/point_out` and `point_in`. Unit tests: `tools/check.sh -p hst-play cutaway_dissolve`.
- Where it hooks in: the task named the in-match cut-away camera (it pointed at `alt_camera.rs`). The close-up between points is the cut-away director's shot (`cutaway.rs`), so the dissolve watches that director's cuts and leaves `alt_camera.rs` unchanged. The alternate camera only appears where its view was the one on screen at the cut.
- The dissolve back starts on the serve's first tick, not on the tick the shot leaves the screen. The shot can show for one more tick, but by then the player has gone to his serve spot, so the held frame is the post-point phase's last. Checked in `context/f63/run6` (contact sheets `context/f63/run6_out.png` and `context/f63/run6_in.png`).

## Not verified / not 1:1
- The length is 14 ticks with an even linear ramp. It was read from the original's captured frames by eye, not measured frame by frame against its alpha values.
- Out of the court, our court picture keeps animating under the close-up. The original's court looks nearly still in point_out, so it may be a held frame there too. The task asked for animating, so it stays live.
- The court copy steps after the match's step, using that tick's positions, so the outgoing court can be a tick ahead of or behind what the match camera alone would have shown. Not compared against a capture.
- In the outgoing court picture, billboards, the sky backdrop, the net hiding (`shadow::EYE_HIDDEN`) and LOD follow the main camera's view, not the outgoing view's. These differences only show faded, during 14 ticks.
- When the picture shown wasn't the match camera's (this machine's own camera, or the alternate camera), the dissolve out holds that camera's last view instead of moving it on. Not compared with the original, which has no such cameras.
- No dissolve in split screen, during instant replays, at a change of ends or at the end of a game. These weren't captured in the original; they still hard-cut as before.
- A cut-away shorter than the dissolve (under 14 ticks before the serve) has no held frame, so it cuts back plainly. Not seen in a match.
- Original-mode pixel aspect (`hud_gamma::pixel_aspect`) isn't applied to the court camera's own image. Not checked with that setting on.
- Online play (rollback re-simulating ticks) wasn't run: the dissolve only reads the match each tick, but a rollback can replay the cut's tick.
- In the shot runs the first dissolve of a fresh data folder skipped its first frame while its pipeline compiled. Later runs, with the pipeline cache, didn't. The loading screen's warm-up should cover a normal start, but that wasn't seen in a normal start.
