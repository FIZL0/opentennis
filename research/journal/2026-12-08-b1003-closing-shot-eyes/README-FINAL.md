# B1003 — what moves a replay's closing-shot eye per point

## Task

Follow-up of B1000 (`2026-12-08-b995-replay-camera-ground/2-B1000-REPLAY-SIDES-FINAL.md`). B1000 left the
closing shots' eyes varying per point: 0x54 by up to 2.35 m off the game's, 0x53 by up to 1.3 m and 0x58 by up to
1.8 m, all in the over slot 5's forced replays. Find what moves them and close them.

## What was measured

Black-box, from the original over PINE. No new recording: the two existing ones.

- `fixtures/replay_cams_s05.bin` (B995, replay on every point).
- `fixtures/replay_sides_every2_s05.bin` (B1000, replay on every 2nd point).
- New ignored research test `closing_eyes` in `crates/hst-sim/tests/replay_camera.rs`
  (`HST_CAMS=<abs path> HST_SHOT=54 cargo test -p hst-sim --test replay_camera closing_eyes -- --ignored --nocapture`).
  It prints a shot's record and script and, for each showing, the game's eye against ours in our subject frame's
  axes. `HST_MIRROR` turns the side. `HST_PITCH` prints the per-frame orbit pitch.
- Reproduced: yes. Main's `every_replay_shot_on_the_games_frames` medians before the change are in
  `context/b1003/before.txt`: 0x54 at 0.21, 1.52, 2.35, 0.23 and 1.22 m; 0x55 at 1.56, 0.25, 1.21 and 1.57 m;
  0x53 at 0.37–0.96 m; 0x58 at 1.39 and 0.00 m; 0x56 at 0.21 and 0.05 m.
- After the change, `context/b1003/after.txt`: every closing shot is at 0.00 m (0x56 and 0x58 at 0.01 m).

## Findings

1. **Held frames.** Record byte 0x45 is set on exactly three shots: 0x53, 0x54 and 0x55. These shots hold their
   reference frames (players, bounce, ball) as they were at the shot's first frame. They don't follow players who
   move after the cut. 0x54's leftover yaw, up to 6.4°, was exactly how far its look-at player (the last hitter)
   moved after the cut. The hold starts at the frame where the shot camera's own shot number turns to this shot,
   one frame before the camera handler's number shows it: the shot starts a frame before it is on screen. With
   that, 0x53 sits at 5.00 m with 0° drift (it was 4.4–6.1 m).
2. **Steps of 7.5°.** 0x54 and 0x55, the shots from behind the last bounce looking down the court, come round
   0, 7.5 or 15° higher in orbit pitch. The steps are exact. The step goes in turn per such shot: 0, 15°, 7.5°, 0,
   15°, 7.5°, and so on. This holds in both recordings (9 shots in the every-point one, 6 in the every-2nd one),
   counting 0x54 and 0x55 together. Other shots (0x53, 0x58 and so on) don't advance it. Both recordings start
   from save-state slot 5 at step 0. It isn't geometry: distance to the net, court half and players' places
   showed no pattern.
3. **The step eases in.** In the game the step settles by about frame 50, slower than the 50-frame segment in
   ours. The base shot (step 0) lags the same way. That is the game's camera easing in after a cut. It isn't
   ported: the tests skip each shot's first 30 frames for it. Past frame 40 ours is within 0.25 m, and from about
   frame 60 it is exact.
4. **0x56 and 0x58.** These turn their offset with yaw (record byte 0x47) and have a look-at frame, the ball. The
   eye's offset turns from the direction the subject's own spot (before the offset) faces the look-at frame, turned
   by the yaw channel. It doesn't use the subject frame's own axes: their facing has nothing to do with the shot,
   so the error turned round during the shot. The view takes the same axes. Eye and look are then exact (0.00 m
   on every frame).

## Changes

- `crates/hst-sim/src/cutaway.rs`:
  - `rec::HOLD_FRAMES` (record byte 0x45): a `Shot` keeps the frame table (`FRAMES`, 0x79 frames) from its first
    step and builds every step from it.
  - `Shot::raise(step)` lowers the pitch channel's keys after the first by `step × CLOSING_STEP` (7.5°), for the
    `CLOSING_RAISED` shots 0x54 and 0x55.
  - `closing_step(before)` gives 0, 2, 1 in turn.
  - `Shot::basis`: for offset-turning shots with a look-at frame, the axes face the look-at from the subject's
    spot. New helper `facing`.
- `crates/hst-play/src/play/replay_camera.rs`: `ReplayCamera.closing` (serde default) counts the closing shots
  started. Each replay shot gets `raise(closing_step(closing))`. Added field only.
- `crates/hst-sim/tests/replay_camera.rs`:
  - `every_replay_shot_on_the_games_frames` starts each shot one frame early, where the shot camera's own number
    turns to it. It gives 0x54 and 0x55 their steps in turn. It skips shot pieces the recorder lost frames of (a gap
    under a second, no longer starting at its cut). It holds 0x53..0x5a to 0.2 m (it was 2.6 m for the closing
    shots).
  - New ignored research test `closing_eyes`.

## Tests

- `tools/check.sh -p hst-sim`: 354 pass.
- `tools/check.sh -p hst-play replay_camera`: 6 pass. `cutaway`: 12 pass.

## Not verified / not 1:1

- The step counter's start and scope. Both recordings start from save-state slot 5 at step 0, so a counter starting
  at 0 fits. Whether the game resets it per match, or keeps it from power-on, wasn't recorded. Ours counts per
  replay camera (per match session).
- Natural replays (match point only, for bot matches) never showed 0x54 or 0x55. The turn order comes from forced
  replays only.
- The camera's ease-in after a cut (the first 30–60 frames of every shot, the step included) isn't ported. It was
  there before; left to B996's feel pass.
- Not watched in our game. A bot match only replays at match point.
- 0x57 and 0x59 (byte 0x47 and a look-at frame like 0x56 and 0x58), and 0x45..0x48, weren't re-measured here.
  They follow the same rule.
- Whether the hold is tied to record byte 0x45 or to the shot's own behaviour can't be told apart. The byte is set
  on exactly the three shots that hold.
- Strokes outside this task keep B1000's offsets (0x37 0.88 m, 0x3d 1.01 m, 0x41 1.26 m, 0x45 0.34 m).

## Review

A fresh spec review of the diff raised these points. Outcomes:

- `crates/hst-play/src/play/replay_camera.rs` is not on the task's files line. Kept on purpose. It is one added field and three lines, so the game itself uses the pitch steps. Without it only the test would.
- The facing-before-offset rule applies to every shot that turns its offset and has a look-at frame, not only 0x56 and 0x58. Kept. That is what the rule says. Every replay shot in the test still passes its limit (0x52–0x5a at 0.00–0.01 m).
- The test steps each shot one frame early, where the shot camera's own number turns. The game build does not. This is not a mismatch. Our replay camera holds the frames at its own first step, which is the shot's first frame there. The test's early step only lines our first frame up with the recording's.
- The step counter's start and reset per match is unverified. It is already listed under Not verified.
- In the test, closing shots skipped as resumed pieces do not advance the counter twice. A resumed piece is the same shot. Noted, no change.
