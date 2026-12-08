# B1016: radial speed lines on the instant replay still shot

## Summary

B1014 saw that the original draws radial speed lines over the still shot (shot 0x52), and ours drew none. Now a fan of
light bands is drawn from the spot where the ball was hit, at the hit, for 18 drawn frames. The bug was reproduced
before the change and is gone after it. Angles and timing were compared by eye, not band for band.

## What the original does

Found black-box from PCSX2 screenshots of replay 8 from the slot-5 save on the ruins court, loaded from a scratch
state in slot 8 at quarter speed. One screenshot per load, at a set vsync.

- **On and off.** The lines come on at the hit (the frame before: none). They stay at full strength for 17 to 18 drawn
  frames (vsync 18535 to 18551 on; 18553 off), then go at once, with no fade. Measured by the sky's stripe contrast:
  about 2.2 to 2.7 while on, 0.2 after.
- **Look.** Light bands about 1.6 degrees apart, roughly half light and half clear, soft-edged, of slightly uneven
  width. At their brightest they add about 31 to 37 of 255 to the sky. The gaps add nothing.
- **Where they fan from.** From the hit spot, which stays put in the world. As the camera turns to follow the ball, the
  fan's middle drifts with the hitter, not the ball. The middle is clear within about 0.3 of half the picture's height
  round the spot.
- **Layering.** They lie over the sky and the court floor but under props: a pillar in front cuts the streaks off.
- **Camera byte.** The camera-shot byte the capture reads still says the close-up while the lines show. It turns to
  0x52 about 46 frames later. B1014's still shot starts at the hit, which is when the lines show.

## What changed

Code:

- `crates/hst-play/src/play/replay_camera/speed_lines.rs` (new): a fixed fan mesh of 200 bands with fixed
  pseudo-random widths and strengths (not the match's random numbers), placed under the match camera. Each frame it is
  moved to the hit spot's place on the picture, scaled to the field of view, and added onto the scene. It is shown for
  18/60 s of real time from the still shot's start.
- `crates/hst-play/src/play/replay_camera.rs`: a `still_on` accessor and the module's plugin.

## Tests (before / after)

- Bug task: reproduced yes.
- Before (main): our still shot screenshots show no lines. `context/b1016/before/s1a-c.png` and `s2a-c.png`, taken by a
  driver that watches our log and screenshots 0.05, 0.25 and 0.45 s into each still shot.
- After: the same driver, `context/b1016/after2/s*.png`. Lines show in the first two shots of each still shot and are
  gone in the third.
- Pairs (git-ignored): `context/b1016/pairs/orig_vs_after.png` and `context/b1016/pairs/before_after.png`.
- Unit tests (`hst-play`, module `speed_lines`): the 18-frame window; the fan's clear middle and its reach past a 21:9
  corner; the spot's projection.

## Not verified / not 1:1

- **Layering.** Ours lie over everything in the 3D picture, props and players too. The original's lie under props. Our
  renderer draws the floor and props in one opaque pass, so the fan cannot go between them without a render-order
  change.
- **Timing.** 18 frames at 60 Hz is 0.3 s in real time. The original's 18 were measured in slow motion. Whether it
  counts drawn frames or something else at other replay speeds is not known.
- **Band pattern.** The count, widths and strengths are matched by eye and from one frame's sky stripes, not band for
  band. Whether the original's pattern changes from frame to frame was not checked.
- **Different point.** The compared frames are not the same point or court. Original: ruins court, slot 5. Ours: stage 1,
  bot match.
- **Split view.** The split view's second camera gets no lines, since replays fill the screen.

## Capture method

- The original: `context/b1016/shootv.py`. One screenshot per state load, because PCSX2's hotkey screenshots take
  several seconds, so each frame needs its own load.
- Ours: `context/b1016/drive.sh`. `HST_REPLAY_EVERY=1`, an all-CPU bot match on stage 1. Screenshots are fed through
  `HST_KEYS=@file` when the log says the still shot has started.
