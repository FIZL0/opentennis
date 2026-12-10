# B1086: instant replays stop using the fixed tracking cameras

Task B1086: instant replays followed a fixed tracking camera (0xe, 0xf, 0x10) for most of the shot. Reported in
bug reports 20261210-153355 and 20261210-153449 (user, 2026-12-10). Replay 4 held 0x10 and replay 7 held 0xf for
about 7 s, missing the play, then jerked to the close-up 0x26 at the winning hit.

## Cause

The tracking pair follows the match's △ changes (B1057). The disc's pairs are [0x6, none], [0x14, 0x15],
[0x10, none], [0x8, none], [0xf, none]. After 2 or 4 △ changes a replay tracked a fixed camera. A fixed tracking
shot also held off every pick but the winning shot's (B1029b's `tracking_fixed` in `pick_starts`), so the serve
shot was skipped too.

## What changed

- `crates/hst-sim/src/cutaway.rs`: `ReplayPicks::tracking` never returns a fixed camera. New `FIXED_TRACKING`
  (0xe..=0x10). It takes the pair's other camera when that one moves, else `MOVING_TRACKING` 0x8 (0x9 with more
  than two players).
- `crates/hst-play/src/play/replay_camera/hold.rs`: removed `pick_starts`' fixed-shot hold-off.
- `crates/hst-play/src/play/replay_camera/feel.rs`: removed the skip in `an_asked_replay_opens_on_the_serve_camera`.
- `crates/hst-play/src/play/replay_camera.rs`: two comments updated.

Presentation only: no sim RNG or match timing change. The fix is ours, not the original's: the original did use
the fixed cameras after 2 or 4 △ changes. Replays after those changes now differ from the original (user decision).

## Tests

- `replay_camera/feel.rs`, `replays_after_camera_changes_track_the_ball`: frame loop on a bot match (characters
  6 and 1), asked replays with □, started with 2 and with 4 △ changes. Old rule and hold-off gave
  [0x10, 0x38, 0x53, 0x10, 0x33, 0x5a, 0x10, 0x2b, 0x54]: each opens on 0x10 and holds it to the close-up.
  With the fix: [0x1d, 0x8, 0x38, 0x53, 0x21, 0x8, 0x33, 0x5a, 0x1e, 0x8, 0x2b, 0x54]: serve shot, tracking on
  0x8, close-up, closing shot, the same for 2 and 4 changes.
- `crates/hst-sim/tests/replay_tracking.rs` (new, 2 tests): the disc pairs give 0x6, 0x15, 0x8, 0x8, 0x8, or 0x9
  for the fixed ones with four players. A fixed camera takes its pair's moving partner. Both failed on main
  ([6, 21, 16, 8, 15]).
- `tools/check.sh -p hst-play replay`: 80 passed.

## Not verified / not 1:1

- No `--shot` sheet of the replay. A `--shot` run can't press △ inside a replay on cue: HST_KEYS fires on real-time
  seconds while HST_CLIP steps game time, and the all-CPU match takes no keyed △. Checked through the frame-loop
  test instead.
- 0xe is in no disc pair. It is excluded for completeness.
