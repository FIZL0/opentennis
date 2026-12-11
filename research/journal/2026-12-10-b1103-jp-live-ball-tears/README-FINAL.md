# B1103: Japanese live-ball diverged frames

## Task

The Japanese live-ball test (`crates/hst-sim/tests/live.rs`, `live_ball_frames_match_the_game`) allowed 63 diverged frames in `fixtures/m163a1a/jp-bot-match.bin` (court 2, singles, Japanese build). We thought these came from a court-2 surface bounce rule (material 34) or a Japanese-build rule. The plan was to record a US match on court 2 to tell which, then port the rule spec first.

## Reproduced

Set the allowance to 0 on main's code:

    SCPS-15113 Japan 1.00: 63 frames diverged (5167 frames bit-exact)

Output is in `context/b1103/before.txt`.

## Finding

1. Material 34 is the ball's last contact on 5114 of the 5229 flying frames of that recording. The whole match is on court 2, so the link to court 2 meant nothing.
2. In nearly every failing pair, the first frame's position matches our one-frame step, but its velocity matches our two-frame step (the velocity of the next frame). The following frame then fails because it starts from that wrong velocity. Four pairs held the whole ball (position and velocity) one frame ahead, followed by a frame that only moved the ball's frame counter. That points to a sample read in the middle of an update, not to a rule.
3. Decisive: the same match was re-recorded from the same state (`jp-bot-match.p2s` loaded into slot 8 of PCSX2 copy 3, `tools/record_p2m2.py 8 … 9000`), giving `context/b1103/run1/jp.bin`, now kept as `fixtures/m163a1a/jp-bot-match-2.bin`. It diverges on only 18 frames, almost all at other vsyncs. The two recordings agree on position and velocity at 7378 shared vsyncs and differ at 293 (a frame torn in one of them).
   - Replaying only the frames both recordings hold byte for byte: 4275 frames bit-exact, 0 diverged, 64 contacts (60 on the court-2 surface, the rest net cord, net and other materials).
   - So our port already matches the Japanese game on court 2. There was no game behaviour to port: no spec phase, and no change to `ball.rs` or `build.rs`.
   - The US-on-court-2 recording the task asked for was not made. With zero divergence on the confirmed frames, it could not show a court-2 or Japanese-build rule, so it would not have told us anything.

## Fix

`live_ball_frames_match_the_game`, Japanese case: it now reads both recordings and replays only the frames they agree on byte for byte (helper `agreeing_frames`). There is no allowance: any diverged frame fails. Thresholds for Japan: more than 4000 bit-exact frames and more than 60 contacts. The US and European cases are unchanged. All 8 tests in `live.rs` pass.

## Not verified / not 1:1

- Why the recorder tears the Japanese game more often than the US or European ones is not known. A guess: its frame logic runs at a different point in the vsync, where the recorder's 4 ms post-tick wait lands.
- A frame torn identically in both recordings would be trusted wrongly. The byte-for-byte check over the whole ball struct makes that very unlikely, and none showed up.
- Frames torn in either recording (about 900 flying frames) are no longer checked.

## Follow-ups

- T160: make `tools/record_p2m2.py` never keep a mid-update sample, so one Japanese recording replays clean on its own.
