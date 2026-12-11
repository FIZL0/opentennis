# T163: Japanese live-ball test on one recording

## Task

`live_ball_frames_match_the_game` in `crates/hst-sim/tests/live.rs` compared the Japanese ball against two recordings and kept only the frames both held alike. That allowance covered the sampling errors T160 removed from the recorder.

## Change

The test now replays one recording, `fixtures/m163a1a/jp-bot-match.bin` (T160 run1), on every flying frame, with no allowance. The second recording (`jp-bot-match-2.bin`) and the `agreeing_frames` helper are gone from this test. T160 made `tools/record_p2m2.py` keep only samples taken between the game's updates, so one clean recording is enough.

## Result

`HST_FULL_TESTS=1`, no failures. Bit-exact frames:

- US: 12498
- Europe: 19371
- Japan: 6026 (contact frames by material `{2: 2, 28: 1, 34: 86, 48: 1}`)

## Not verified / not 1:1

none

`jp-bot-match-2.bin` stays on disk: `crates/hst-sim/tests/score.rs` (post-point replay) still reads it. That file is not part of this task.
