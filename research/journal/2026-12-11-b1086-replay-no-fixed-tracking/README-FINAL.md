# B1086: instant replays stop tracking on fixed cameras

## Task

Instant replays should follow the play. Reports 20261210-153355 and 20261210-153449: in replay 4 the camera held 0x10, and in replay 7 it held 0xf, for about 7 s. It missed the play, then jerked to close-up 0x26 at the winning hit.

## Cause

The disc's replay tracking pairs (US 1.00) are [0x6,-], [0x14,0x15], [0x10,-], [0x8,-], [0xf,-]. The pair a replay uses is the number of times △ (Change Camera) restarted a replay this match (B1057). So after 2 or 4 presses, every replay tracked on a fixed camera.

The old `pick_starts` hold-off (`tracking_fixed`) also skipped the serve shot while a fixed shot showed.

## Reproduced

Yes. The new test `crates/hst-sim/tests/replay_tracking.rs` failed on main with "replay 2 tracks on fixed camera 0x10".

A temporary headless probe (bot match, □ on every post-point, `ReplayCamera.changes` preset to 2 or 4; not committed) printed each asked replay's shots as (camera, frames) in hex.

- Before (main), pair 2: [(10, e1), (38, 6f), (53, 6d)], [(10, 338), (33, 76), (5a, 7a)] ... The camera sits on 0x10 from the first frame up to 0x338 frames, with no serve shot, then cuts straight to the close-up.
- Before (main), pair 4: the same with 0xf.
- After, pairs 2 and 4: [(1d, 5e), (8, 83), (38, 6f), (53, 6d)], [(21, 5e), (8, 2da), (33, 76), (5a, 7a)] ... The serve shot comes first, then the moving tracking camera 0x8, then the close-up and closing shot.

The timelines are in `context/b1086/` (scratch, git-ignored).

## Fix

- `ReplayPicks::tracking` in `crates/hst-sim/src/cutaway.rs` swaps a fixed camera (new const `FIXED_TRACKING` = 0xe..=0x10) for the pair's other non-fixed camera. If there is none, it uses `MOVING_TRACKING` (0x8, or 0x9 with more than two players).
- Removed the now-dead `tracking_fixed` hold-off in `replay_camera/hold.rs` `pick_starts`, and the matching skip in `feel.rs`'s `an_asked_replay_opens_on_the_serve_camera`.
- Presentation only. No sim RNG or match timing is touched.

## Tests

- `tools/check.sh -p hst-sim --test replay_tracking`: 2 passed (was failing).
- `tools/check.sh -p hst-play replay_camera`: 28 passed.

## Not verified / not 1:1

- Deliberate change from the original: the original does track on these fixed cameras. Replays here no longer do (user decision 2026-12-10).
- No `--shot` sheet or clip of the release binary. Reaching pair 2 or 4 needs two or four timed △ presses in a replay through `HST_KEYS`. This was checked with the headless frame-loop timeline instead. The cut from 0x8 to the close-up is the same kind of cut the 0x6 pair already makes, but it wasn't looked at by eye.
- Only the US 1.00 disc's pairs were printed. The test runs on every disc present.
