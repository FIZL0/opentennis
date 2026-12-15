# B1142 — instant replay still shot now tilts like the original's

## Task

On 2026-12-11 the user said the replay's still shot (camera shot 0x52, which follows the
0x37 and 0x4d close-ups at the hit) still looked wrong after B1014. Fix the eye, aim,
framing and the choice of when it plays, until it matches the original by eye.

## What we checked

- **When it's chosen.** In the original's 22 recorded replays
  (`fixtures/replay_cams_s05.bin`), a still follows every 0x37 or 0x4d close-up (3 of 22).
  Our replays show the same pattern in-app, for example `0x6 0x1f 0x6 0x37 0x52 0x56`
  and `0x6 0x20 0x6 0x4d 0x52 0x58`. This matches.
- **Numbers, fed the original's frames.** Our still's numbers match the original's:
  - Eye: the same as the close-up's last eye (exact).
  - Field of view: eases from the close-up's (about 70°) toward 40° over hit-to-landing.
    The original reaches about 52–60° by the end of the shot.
  - Roll: starts at the close-up's tilt (about 20° for 0x37, 0 for 0x4d) and levels out.
  - Aim: lags the ball, as the original's does.
  - In-app log: roll 0.34 rad at hand-over, levelling to 0.09 rad over 31 ticks, eye held.
- **Motion smear during the whip pan.** Ours already shows the afterimage.

## Cause

The numbers were right, but the picture was not. The drawn camera is built from the match
camera rig (eye, pitch, yaw), which drops the view's roll. So no replay shot's roll reached
the screen. The close-ups' tilt-in and the still's opening tilt of about 20° were lost: our
still looked level, while the original's is visibly tilted.

## Fix

- New file: `crates/hst-play/src/play/replay_camera/tilt.rs`. While a replay is showing, a
  system turns the drawn camera about its line of sight, to the shown view's up. It blends
  between the last two ticks' views, as the rig does. It runs after the match camera's rig.
- Registered in the plugin in `crates/hst-play/src/play/replay_camera.rs`.
- `crates/hst-play/src/play.rs` is unchanged.

Side effect: the fix applies to every replay shot, so the close-ups' own roll now shows
too. The original shows it as well.

## Verified

- New test: `play::replay_camera::tilt::tests::the_picture_tilts_with_the_replay_shot`.
  It runs a bot match with replays forced on. Whenever the shown replay view is rolled, the
  drawn camera's up must equal the view's up. The test also requires that a still shot
  appears.
- Without the system the test failed: `shot 0x38: the picture's up ... for the view's ...
  (5.9° from level)`. With it, the test passes.
- `tools/check.sh -p hst-play replay_camera`: 33 passed.
- Only the 0x37 still was recaptured in-app after the fix. 0x4d has no roll, so it is
  unaffected.

## Pairs (captures, git-ignored)

Captures are in `context/b1142/`. Nothing from them is committed.

- `context/b1142/pairs/still_0x37.png`: three labelled rows.
  - Original: `orig1`, ruins court, 0x37 cutting to the still.
  - Ours before the fix: `ours6`, level.
  - Ours after the fix: `ours7`, tilted and levelling out.
- Other original captures: `context/b1142/orig1` (0x37 near the end), `orig2` (0x4d, high
  view looking down), `orig3` (0x37 at the far end on a lob; the camera pitches up into the
  sky after the ball).
- Ours: `context/b1142/ours5` (0x37 and 0x4d stills before the fix), `ours6`, `ours7`.

## Not verified / not 1:1

- **Different courts and points.** The original's captures are on the ruins court; ours are
  on the stage-1 park court. They are not the same rally, so the comparison is by eye only.
- **Field of view.** Ours eases to 40° by landing time; the original ends at about 52–60° by
  the shot's end. Close by eye; left as is.
- **Close-up eyes.** Early in the close-up they run 0.3–1.6 m off the original's. They
  converge by the hit, where the still takes its eye. Not chased.
