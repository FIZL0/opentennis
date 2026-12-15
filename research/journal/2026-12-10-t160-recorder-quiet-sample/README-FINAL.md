# T160: recorder samples only between game updates

## Task

`tools/record_p2m2.py` sometimes sampled the Japanese game in the middle of an update. That is how B1103 found 63 diverged flying frames in `fixtures/m163a1a/jp-bot-match.bin`, and 18 in a second run, at different frames. The goal: one Japanese recording that replays clean on its own.

## Measured

Scripts are in `scripts/t160/` (in this journal): `write_timing.py`, `frame_trace.py`, `region_phase.py`, `update_phase.py`. Setup: PCSX2 copy 4 with the Japanese disc and `jp-bot-match.p2s` in slot 8. That state needs PCSX2 2.9.179, so it was launched with `HST_PCSX2_BIN=pcsx2-qt`; the copies' default v2.9.52 refuses it. The US disc was in slot 5.

1. The game steps the match, and the live ball, right before the frame clock ticks, not after. In the Japanese game the ball's words change 0.3 to 0.7 ms before the tick, over about 0.4 ms, in three bursts: the frame counter word first, then the other fields, then position and velocity. The gaps between bursts are long enough for two whole-sample PINE reads (about 0.16 ms each) to agree. The US game has the same phase: its count moves about 14 ms after the previous tick, which is just before the next one.
2. Under host load PCSX2's frames stretch (up to 500+ ms) and then catch up: frames of about 4 ms, sometimes two updates in one frame period, then none. So an update can land anywhere in wall time, including inside the old read that came 4 ms after the tick. Waiting a fixed time after the tick cannot fix it.
3. The match object has an update walk cursor. It rests on the match object's own list head between updates. It also has an update count that goes up by one as each update starts: one per frame, and 0 or 2 in a frame during catch-up (about 2% of frames). The layout is the same in the US and Japanese programs.
4. The old fixture showed the count minus the vsync count flipping by plus or minus one in 1339 places across 9000 frames. Many samples were a whole update ahead or behind, and most of those were not visible to the ball test.

## Fix

`tools/record_p2m2.py` and `tools/pine.py` (`read_words`). A read counts only if:

- the update walk is at rest before and after it,
- the update count did not move,
- the vsync did not tick, and
- two reads agree (the recorder waits while an update runs).

Then each frame's count-minus-vsync offset is judged against the most common offset among the 31 frames around it. A frame that is off by one is skipped and logged: a read taken after the next update ran is ahead, and one taken before this frame's update ran is behind. A lasting shift costs only the frames around it.

## Results

Two new Japanese recordings from the same state, `context/t160/run1` and `context/t160/run2`, 9000 samples each:

- Frames skipped for the count: 37 and 32 (mostly behind).
- Frames skipped for ticking mid-read: about 70 and about 120.
- Each recording alone replays clean in `live_ball_frames_match_the_game`: 6026 and 6170 frames bit-exact, 0 diverged. Before: 5167 bit-exact and 63 diverged.
- The two recordings agree byte for byte on the live ball at all 7885 vsyncs they both hold. Before: 293 of 7671 differed.
- US disc in slot 5, 1800 samples: works, 14 frames skipped for the count.
- All 8 tests in `crates/hst-sim/tests/live.rs` pass.

Fixtures: `fixtures/m163a1a/jp-bot-match.bin` is now run1, and `fixtures/m163a1a/jp-bot-match-2.bin` is run2. Both replay clean, and the test still intersects them. The old pair is kept in `context/t160/orig/`.

## Not verified / not 1:1

- The European disc was not recorded with the new recorder, since no European match was run. It has the same match-object layout per `rec.py`, so it should hold.
- What the update count and the walk cursor mean in the game was inferred from live behaviour, not from the decompile.
- A frame where the game legitimately runs two updates, or none, is skipped, not recorded.
- Pad-manager words may be written outside the update walk. They are still guarded only by the two-read agreement.
- The test still reads two recordings. See the follow-up.

## Follow-ups

- T163: the Japanese live-ball test replays one recording. Drop the second recording and `agreeing_frames` now that `tools/record_p2m2.py` only keeps between-update samples; keep `jp-bot-match.bin` (T160 run1), no allowance.
