# B1011: instant replay slow motion by shot type (spec phase)

Task: B996 matched the common slow-motion row. The original's replays 1, 4, 7 and 8 in B996's recording also slow other ticks, chosen by the shot type. This session is the clean-room spec phase. `SPEC.md` (this dir) describes the director's rows and when each one runs. The next session ports it into `crates/hst-play/src/play/replay_pace.rs`, with the decompile locked.

## Reproduced (before)

`context/b1011/before.txt` compares, per replay, the original's vsyncs per slowed tick with main's current pacing. The main side is a model of `replay_pace`'s ramps and lead-in for the same shot lead.

- Replay 1: original 59, 10. Ours 31, 24, 2, 3, 5, ...
- Replay 4: original 2 for 101 ticks. Ours the same 31, 24, ... pattern.
- Replay 7: original 6, 7, 7, 7, 7, 7, 5, 4, then 2 x7. Ours 3 x12, 2 x5, then 3, 5, 6, ...
- Replay 3 matches (B996).

Reproduced: yes. Main gives every replay the same rows.

## Findings

- A replay with a marked winning smash uses its own lead-in row: a steep curve over the hitter's swing ticks, budget 120 frames, and no slow-down on the hit itself. This fits replay 1 (swing of 2 ticks: 60, then 10 vsyncs) and replay 7 (swing of 16 ticks) exactly.
- A replay whose last shot lost the point (an error, out, net, or an ace) has no highlighted shot. It is first drawn 20 ticks before the last shot (never before the shot ahead of it) and plays 101 ticks at half speed, with one in-between frame each. This fits replay 4.
- Replay 8 is the common rows after all: the lead-in over an 8-tick swing, then the hit's ramp. What looked like a second slow-down is the two ramps with a one-tick offset at the hit. The spec notes it; the port need not chase it (presentation rule).
- The rows for strong shots and dives earlier in a point never slow the game's own replay. They come before the first drawn tick.

## How checked

The row values were read from the game program's table. The frame counts were recomputed in Python for each recorded replay: the smash row at swing lengths 2 and 16, the half-speed row, and the common rows at swing 8. All match the recording within its usual one-vsync jitter on the first slowed tick.

## Next

Port phase: `replay_pace`'s ramps chosen per replay. Extend the B996 frame-loop test in `crates/hst-play/src/play/replay_camera/feel.rs` with a won smash and with a point lost by the last shot.

## Not verified / not 1:1

- The follow-on close-up row (same ramp, cut at +30 instead of +15) depends on a second close-up camera on the hit. Our replay cameras don't have that. The port will use the +15 row always.
- Replay 8 differs from the rows by one tick twice: the tick between the lead-in and the hit's ramp reads 1 vsync, and the hit's ramp plays one more tick before its cut than in replays 3, 5, 9. The original switches to the hit's ramp from the close-up subject's motion, not from the shot tick; which moved wasn't settled from one recording. Not chased (presentation).
- The no-highlight replay's start (last shot minus 20, after the shot before) is taken from the program and the earlier P0b4d3 notes. The B996 recording logged no shot ticks, so replay 4's start tick was not checked against it.
- The strong-shot and dive rows (kinds 1 and 9) were not seen in any recording. Bot points record no strong shots, and those rows can't run in the game's own replay.
- A marked shot with no swing (no lead) was not recorded. The spec keeps B996's 2-tick fallback.
- Only forced replays were recorded (the game's own highlight replay, forced after every point). A replay asked for with Square or Triangle is B997's and is unchanged.
