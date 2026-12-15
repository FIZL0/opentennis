# B1092: replay tracking camera eases onto the new hitter at a hit

## Task

User 2026-12-10, bug report 20261210-155403 (replays 1-3): the moving tracking cameras (0x6, 0x8/0x9, 0x15) jerk at every hit during instant replays.

## Cause

- Printed each tracking shot's record from the US 1.00 disc. 0x6 and 0x15 are aimed at fixed court frames only (identity), driven by their scripts; they read no player frames, so a hit cannot move them. Measured in the headless frame loop: 0x6 never turns; 0x15 turns at most 0.05° a frame. 0x15's script does move to its second angle in one tick after 700 ticks (eye moves 10 m). That is a cut the disc's script makes on purpose, kept.
- 0x8 (and 0x9, the same record, used with 4 players) has no scripted yaw. It turns toward its target, record value 9, which means the shown player's spot = frame 19, the last hitter. At each hit the last hitter changes, so the target jumps across the court. Its yaw follow is clamped, so the view sat at one of two yaws (49.25° / 40.75°) and snapped 8.35-8.5° in one frame at every hit. This matches the task's guess (frames 19/20 swapping).
- The bug report's own log: build 2.5.0 (before B1086) ran 0x6, 0x15, 0x10 and 0x8 in its replays.

## Reproduced

Yes. New test `tracking_cameras_turn_smoothly_across_hits` (`crates/hst-play/src/play/replay_camera/smooth_tests.rs`): bot match, □ asks for a replay in every post-point, the replay's △ count preset to 3 so it tracks on 0x8. It measures the aim's turn per drawn frame within one shot. A tick held n frames in slow motion counts over n frames; a restart or a one-tick eye move over 3 m counts as a cut. Limits: 2° of turn and 0.3 m of eye movement a frame.

- Before (main's code + the test): FAILED "tracking 0x8 turns 8.35° in one frame at tick 350".
- After: passes, at most 0.52° a frame over 10 hits in 2 replays.

Frame sheet (ignored test `smooth_tests::sheet`, yaw of the aim per frame across the hit at tick 350 of the first replay):

- Before: 49.25° up to tick 349, then 40.75° from tick 350 on (one-frame jump).
- After: 49.25 (349) → 49.20, 49.08, 48.88, 48.62, 48.30, 47.92, 47.50, 47.05, 46.56, 46.05, 45.53, 45.00 (361), 44.47 … 41.12, 40.92, 40.80, 40.75 (373), then holds.

## Fix

- First try: easing the role frames themselves (blend the old player's frame to the new one). Not enough: 0x8's clamped yaw follow responds unevenly to its target, so a smoothly moving target still swung the view 2.37° in one frame.
- Landed: new module `crates/hst-play/src/play/replay_camera/role_ease.rs`. `show()` now builds its reference frames through a small `Refs` struct, so it can build them for any set of players. When the players the changing role frames name (last hitter, the one before, the coming record) change inside a shot, the view is built both on the old players' frames and on the new ones, and blended from old to new (eye on a straight line, axes kept square, field of view) with a smoothstep over 24 drawn frames (0.4 s at 60 fps). Drawn frames come from the replay pace (frames each tick stays on screen), so slow motion eases as smoothly (the picture blends between the last two ticks' views by the frame's place between ticks). A second change while easing (spec review) eases on from the view drawn last, held, instead of restarting from the old players' view.
- A new shot is still a cut. Shots that hold their first frame's references (closing shots, new `Shot::holds_frames` in `crates/hst-sim/src/cutaway.rs`) don't ease.
- Presentation only: no sim RNG or match timing touched.

## Tests

- `tools/check.sh -p hst-play replay_camera`: 31 passed (includes the new test and the `role_ease` unit tests).
- `tools/check.sh -p hst-sim cutaway`: passed.

## Not verified / not 1:1

- No `--shot` image sheet of the release binary. Reaching 0x8 needs three timed △ presses during replays via real-time `HST_KEYS`, and the build has no switch to preset the tracking pair. Checked with the headless frame loop's per-frame aim instead (the same view the renderer draws), not by eye.
- 0x9 (doubles) not run: it is the same record as 0x8 and goes through the same code.
- Not compared with the original over PINE. The original snaps too (its 0x8 aims at the last hitter the same way). The ease is a deliberate presentation change asked for by the user, like B1086's.
- A change while easing eases from the held last-drawn view: covered by a unit test only, as the roles and the coming record change on the same tick in play.
