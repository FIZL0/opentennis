# T162: match_s05_post_point passes again

## Task

`match_s05_post_point` (`crates/hst-sim/tests/score.rs`) failed on the shared branch. B1109's merge gate found it.

## What broke it

No code merge did. T160 (recorder samples only between game updates) replaced `fixtures/m163a1a/jp-bot-match.bin` and `jp-bot-match-2.bin` with two new recordings. Fixtures are git-ignored, so `git bisect` finds no culprit commit.

- With the old pair (kept in `context/t160/orig/`), the test passes on the current code.
- With the new pair, only the Japanese disc fails: `vsync 44220: call 5: Some(Point): port asked early (Some((Serve, 192))), game at tick 192`.

## Why

The new recorder skips many more frames in places.

- run1 is missing 1145 game frames, with a run of big gaps between game frames 17417 and 18898.
- run2 is missing 496.
- Both miss game frames 18865 to 18897. That covers the end of one point-over phase (an out-after-net call) and the frame that asks for the next phase.

Merging the two recordings can't fill that hole. So the test's port of the phase kept stepping through the next (serve) phase's samples until it asked there, at tick 192.

## Fix

Test only, in `post_point`. A sample that shows the game has already left the point-over phase means the phase ended in a gap.

- The game asks on the tick before the next phase's tick 1.
- Its frame counter moves one count per tick.
- So the ask tick = last recorded phase tick + (next sample's counter − its tick − last recorded phase sample's counter).
- The port asks for the next sample's phase on exactly that tick.

Checked on the data: within a phase, the counter minus the tick stays constant across gaps, and a new phase's tick 1 is the counter right after the ask.

## Results

- All 15 tests in `score.rs` pass, on the new fixtures and on the old ones.
- The gap phase's call line now comes out as 35 ticks, the same as the other call-5 (out after net) phase in this match.
- The call list matches the old recordings: `[(5, 0), (5, 35), (2, 34), (5, 35)]`.

## Not verified / not 1:1

- The ask tick inside the gap is inferred from the frame counter, not seen. It relies on one counter step per game tick. That holds in every recorded stretch, but nobody looked inside the gap itself.
- A human's press inside a gap can't be seen. The Japanese match is all bots, so this doesn't matter here.
- Why the new recorder dropped so many more frames of run1 around game frames 17400 to 18900 wasn't looked into. That is the recorder's business (T160), not this test's.
