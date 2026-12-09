# B995 — replay camera sometimes sits under the court

## Task

User report (2026-12-08): an instant replay's camera sometimes sits under the court. Run notes from the user: match
every replay shot's placement and cut timing to the original by eye; no culling and no anti-blocking during replays.

## What was measured

- The original, over PINE: `research/journal/2026-12-08-b995-replay-camera-ground/scripts/b995_replay_cams.py` forced an instant replay after every point of save-state
  slot 5's bot match and recorded, per vsync while a replay ran, the shot on screen, the shot camera's number, the
  game's reference-frame table and its camera eye and look. 30000 frames gave 22 replays and 9473 samples:
  `context/b995/run1/cams.bin` (test copy: `fixtures/replay_cams_s05.bin`, git-ignored).
- Original replay structure, per replay: serve shot (0x1d..0x23, about 4 vsyncs), tracking 0x06, stroke close-up
  (0x26..0x4d, about 80..117 vsyncs), closing/bounce shot (0x53..0x5a, about 100 vsyncs). Then 0x61..0x68 is the
  post-point cut-away, which `cutaway.rs` already plays; it is not a missing replay shot.
- Lowest eye in the original's replays: 1 cm above ground (0x2b, 0x2d, 0x45, 0x47, and the cut frames of 0x06, 0x53
  and 0x55). Never below.
- Port, headless probe on a stock court (singles 64 replays, doubles 25): no shot put the eye below ground, and the
  per-shot heights equal the original's (serve shots, 0x56/0x58 at 6 cm, 0x5a at 0.61 m, tracking 6 at 11.9 m).

## Findings

1. Placement: the original shows the stroke close-ups 0x2d, 0x37, 0x38, 0x3d, 0x43 and 0x4d from the hitter's other
   side (orbit turned the other way) in every forced replay. The port always used the scripted side, so its eye sat
   2-8 m from the game's (0x38 at 3.0 m, for example). The side depends on the shot number only, whatever the court
   half, forehand or backhand. 0x26, 0x2b, 0x30, 0x31, 0x33, 0x3e, 0x41 and the bounce shots orbit as scripted.
   Conflict: B172's fixture (slot 5's natural match-point replay) shows 0x38 on the scripted side, so some state
   also decides the side (forced or natural replay, replay count?). Not found; it is a follow-up task.
2. Under the court: not reproduced. The user's match (match-debug 2026-12-08_13-16-54: court mod gag_c15_ooedo, mod
   characters, close camera). That court mod lays a fallen-leaves mesh 4 cm over its court surface, and the original's
   1 cm close-ups put the eye under that layer. A 1 cm-eye still shot on that court (`context/b995/eye/before_mod_1cm.png`,
   via HST_EYE) did not show a clearly under-court view, and the stock-court shot failed to apply the eye. So the
   leaves layer is a likely cause, not a proven one.

## Changes

- `crates/hst-sim/src/cutaway.rs`: `replay_mirror(n)` gives which replay shots orbit the other way (finding 1).
- `crates/hst-play/src/play/replay_camera.rs`: the replay camera starts shots with `replay_mirror`. `ReplayFloor`
  keeps a replay's eye 1 cm above the ground under it (`CLEAR`, the original's lowest): the court plane on a disc
  court (no change there, the original never goes lower), and a court mod's flat pieces up to 0.5 m high (built once
  from `court_mod::solid`). `uncull` holds `cull::hold` while `g.instant.replaying`, so nothing is culled, hidden or
  moved out of the way during a replay (net and eye hide passes, crowd cull and the court mod clear view all check
  `cull::Off`).
- `crates/hst-play/src/play.rs`: one added line registering `replay_camera::plugin`.
- Tests: `crates/hst-sim/tests/replay_camera.rs` `every_replay_shot_on_the_games_frames` (each replay shot fed the
  game's frames with `replay_mirror`: median eye within 1.5 m for strokes, 2.6 m for the others, and the eye never
  under the court; it fails with the mirror off, 0x38 at 2.98 m). `crates/hst-play` `the_replay_eye_stays_above_the_ground`
  (the floor rule).
- Results with the fix (median eye distance from the game's): strokes 0x26, 0x2b, 0x2d, 0x30, 0x31, 0x33 and 0x38
  0.00 m; 0x47 0.34; 0x4d 0.37; 0x43 0.42; 0x3e 0.44; 0x37 0.88; 0x3d 1.01; 0x41 1.26; 0x45 2.58 (either side).
  Bounce shots: 0x53 0.4-1.0; 0x55 0.25-1.57; 0x56 about 1.0; 0x58 0.65-1.98; 0x54 0.2-2.35 (varies per point);
  0x5a 2.39.

## Tests

- `cargo test -p hst-sim --test replay_camera`: both tests pass. With `replay_mirror` turned off,
  `every_replay_shot_on_the_games_frames` fails: shot 0x38 sits 2.98 m off the game's eye. This is the failing
  test before the fix.
- `tools/check.sh -p hst-play replay_camera`: 6 tests pass, `the_replay_eye_stays_above_the_ground` among them.
- Follow-up: B1000 (the orbit side's state part, the remaining eye offsets). Note on B996 (cut timing).
- Source and results: `research/journal/2026-12-08-b995-replay-camera-ground/scripts/b995_replay_cams.py`, `context/b995/run1/cams.bin`.

## Not verified / not 1:1

- The under-court view itself: not reproduced. The fix (leaves-layer floor plus 1 cm clearance) is reasoned, not seen.
- Side-by-side screenshots per shot (original vs ours) were not taken: the port's bot match did not reach a replay in
  the shot run (`context/b995/port1/` has no replay frames). B996 does the side-by-side feel pass.
- Cut timing was not compared frame for frame (original vsyncs vs port ticks and replay pacing): left to B996.
- The orbit-side rule's state part (the finding 1 conflict): open, see the follow-up task.
- 0x2e and 0x46 (special-costume variants of 0x2d and 0x45) were not seen; they stay scripted.
- Remaining eye offsets: 0x45 at 2.6 m, 0x5a at 2.4 m; 0x54 and 0x58 vary per point in the game but are constant in ours.
- Mod courts' floor: only flat pieces under 0.5 m, opaque or blended but not `@add`/`@sub`, count. A sloped mod floor
  is not handled.
