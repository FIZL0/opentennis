# B1015: instant replay close-ups circle onto their angle

## Task

Replay close-ups 0x37, 0x3d and 0x41 (and 0x3e, 0x43, 0x45, 0x47, 0x4d to a lesser degree) sat 0.3 to 1.3 m off the
original's eye on its own recorded frames (median distance, test `every_replay_shot_on_the_games_frames`).

## Reproduced

Yes. On main's code the test printed these medians: 0x37 0.88 and 0.90 m, 0x3d 1.01 m, 0x41 1.26 m, 0x3e 0.44 m,
0x43 0.42 m, 0x45 0.34 m, 0x47 0.34 m, 0x4d 0.37 m.

## What differed

Found black-box, from the recording `fixtures/replay_cams_s05.bin` and the other-side recordings
`fixtures/replay_sides_every2_s05.bin` and `fixtures/replay_sides_natural_s05.bin`.

Every stroke close-up a replay opens with (picked at the hitter's swing, cut from the match camera) starts with its
orbit swung round. The orbit's yaw channel sweeps in a straight line onto the scripted yaw, and lands on it exactly at
the hit (the vsync where the ball turns back). The port started already on the scripted angle.

- For the shots whose subject is a fixed spot (0x3d, 0x45, 0x47), the start is exactly 70 degrees further round. A fit
  of the sweep's start gives 70.0 degrees, and the eye is within 1 mm for 0x45 and 0x47.
- The direction is the same (+70 degrees in the channel) whether the shot is mirrored or not, and on either replay
  side. On the other-side recordings, +70 degrees beat no sweep on all 13 close-ups, and -70 degrees was always worse.
- Shots that run long past the hit (0x26, 0x2b, 0x2d, 0x30, 0x31, 0x33, 0x38) sweep too. Their median, measured past
  frame 30, mostly falls after the hit, which is why they already passed.

## What changed

- `crates/hst-sim/src/cutaway.rs`: new `SWING_SWEEP` constant (70 degrees). `Shot::roll_in`, which the replay player
  already calls at the pick with the ticks left to the hit (B1014), now also sweeps the yaw from scripted + 70 degrees
  down to scripted over the same frames.
- `crates/hst-sim/tests/replay_camera.rs`: `every_replay_shot_on_the_games_frames` starts each stroke close-up with
  `roll_in` to its hit, the way the replay player does. The close-ups' bound went from 1.5 m to 0.7 m.

After the change (same test, passes): 0x41 0.08 m, 0x3d 0.17 m, 0x45 0.00 m, 0x47 0.00 m, 0x3e 0.16 m, 0x43 0.10 m,
0x4d 0.31 m, 0x37 0.46 and 0.59 m. All the others are unchanged. The 0.7 m bound fails on main (0.88 to 1.26 m).
hst-play's replay_camera feel tests still pass, including B1014's still-shot handover and low close-ups.

## Not verified / not 1:1

- Close-ups on the player's own frame (subject the pelvis, e.g. 0x37, 0x38, 0x26, 0x30, 0x4d) sweep by a varying
  amount (best fits 36 to 86 degrees instead of 70) and with a pitch part (up to 14 degrees either way). Their sweep
  is also slightly curved rather than straight. No rule was found for that in the recordings, so the port uses 70
  degrees for all. This leaves 0x37 about 0.5 m and 0x4d about 0.3 m off in the middle of the sweep; both end on the
  game's eye at the hit.
- The original's distance also changes a little during some sweeps (0x41 starts at 5.33 m instead of 5.0 m; 0x37 at
  4.64 m vs 4.5 m). Not ported.
- Checked only against the recorded frames with the test. No side-by-side screenshots of a replay in our renderer
  against PCSX2 were taken in this task.

## Reported during the task

While this ran, the user (testing live) reported that replays seem to start late in the rally, cut between cameras too
quickly, and seem to lack the original's camera angles and slow motion. This task's sweep makes the opening close-up
circle in instead of sitting still. The late start and the slow motion are a separate issue, filed as follow-up
B1022 (see below).

## Follow-up filed

B1022: "Instant replays (user, live test 2026-12-08): the replay seems to start late in the rally, cuts between
cameras too quickly, and seems to lack the original's camera angles and slow motion." Files:
`crates/hst-play/src/play/instant_replay.rs`, `crates/hst-play/src/play/replay_camera.rs`. After B1015.
