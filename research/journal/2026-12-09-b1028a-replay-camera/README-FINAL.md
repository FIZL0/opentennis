# B1028a: a replayed point goes the same way as the live one

## Problem

Bug reports `20261209-042616` and `20261209-043032`: court 4 with the walkers, a robot umpire, iOS touch controls. On the phone, an instant replay could show the point going another way than it was played: a player ran the other way, and the point ended differently.

## Reproduced

- `resume_tests` (`crates/hst-play/src/play/instant_replay/resume_tests.rs`) had none of the camera systems. Added `cutaway::plugin` (which runs `replay_camera::step`) and `replay_pace::plugin` to its app.
- The test's state hash now leaves out the camera itself (`Game`'s `cam`, `prev_view`, `cam_cut`). That is presentation: the replay camera rewrites them on purpose.
- On the unfixed code:
  - `a_replay_reruns_its_point_and_leaves_the_match_as_it_was` failed on court 0: `replay 1 tick 343: state differs from the live point's (Rally)`.
  - A new court-4 test, `a_replay_among_the_walkers_reruns_its_point`, failed: `replay 5 tick 71 … (Rally)`.
  - The nudged test failed too: `replay 6 tick 2`.
- With the fix, all three `resume_tests` pass, and the `replay`, `cutaway` and `npcs` filters pass (51, 12 and 11 tests).

## Cause

The match reads the shared match camera (`Game.cam`) for gameplay:

- `own_camera::flipped` turns a human's stick by a half turn when the camera's eye is on the +z side. Offline, with one human, there is no `cam_of` entry, so the shared camera is what counts.
- The shared camera eases from its own previous view every tick.
- `npcs`' `match_news` gives the walkers the camera's eye.

During a replay, `replay_camera::step` (and the cut-aways) write `Game.cam` to draw the replay. So the replayed ticks read the replay camera's view instead of the match camera. A shot from the other end mirrored the replayed stick, and the match camera drifted away from the live one.

B1028 already put the live match back untouched after a replay. This change makes the replay itself show the same point.

## Fix

- New module `crates/hst-play/src/play/replay_camera/shared.rs` with a resource `MatchCam`:
  - `keep` runs after `simulate` and before `cutaway::step`. While replaying, it stores the match camera that the tick stepped, tagged with the replay count and the tick.
  - `put_back` runs after `remember` (which takes the drawn view for blending) and before `control`. At the start of the next tick it puts the stored camera back, if it is still the same replay and tick. A △ restart is not overwritten: it puts back the serve's own camera.
- Registered by `replay_camera::shared_plugin`, which `cutaway::plugin` calls next to `replay_camera::step`.
- `npcs::step` gives the walkers `MatchCam`'s eye on a replayed tick. `npcs::step` has no fixed order against the cut-away and replay camera systems. With the scheduler's order in the test the override was not needed; it stays so the order cannot matter.

## Ruled out

- The brief's second lead, `replay_pace`'s skip clearing the umpire's voice. With `replay_pace::plugin` in the test app the hash still matches tick for tick. That field is only the voice to play this tick, and the sound system consumes it.

After review: the test hash now compares the kept match camera (MatchCam) in place of the drawn one during replays, so a drifting match camera fails the test directly; npcs::step is ordered after `shared::keep`. The replay skip was confirmed to run in the test (1523 skipped ticks across the three tests) with every compared tick matching.

## Not verified / not 1:1

- Not tried on the phone itself. iOS touch input was not exercised: the test drives pads, a stick-less d-pad person. Touch maps to the same stick path, so it should be covered, but that is unverified.
- Carts (court 5) still read the replay camera's view during replays, on purpose. They run on through replays and are not rewound (`carts::keep`/`put_back`), so they cannot split the replayed point.
- After the point, a replay's walkers can differ from the live ones. Live cut-aways moved the camera the walkers saw; the replay has none. This is harmless: the match goes back to the live state after the replay (B1028).
- No comparison against the original was needed: this is presentation and replay determinism, not a port.
