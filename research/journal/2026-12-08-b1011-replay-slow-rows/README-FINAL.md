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
- The follow-on close-up row (row 4, cut at +30) is not ported. Our replay cameras have no second camera on the hit, so every won rally shot uses row 5.
- Replay 8's two one-tick differences (the switch and the cut, driven by the close-up's motion and not the shot tick) are not chased. Everything is on the shot tick, per the presentation rule.
- The no-marked-shot replay's first drawn tick was checked against the spec only. No recording with shot ticks was made (the B996 recording logged none).
- Rows 1, 2, 7 and 9 are not ported. They never run in the game's own replay (spec step 5). Row 7 paces as row 6.
- No new PCSX2 capture this session. The frame-loop test is checked against the numbers in the B996 recording (`context/b996/run1/orig.txt`), as the spec gives them. Each recording's first slowed tick reads one vsync short. The port gives the row's value.
- A marked shot with no swing seen keeps B996's 2-tick fallback. The original has not been seen doing this.

## Port phase

Port in `crates/hst-play/src/play/replay_pace.rs`, from `SPEC.md` with the decompile locked.

- The replay's pacing now picks a slow-motion row by the point's winning shot. The shot is marked the same way as the replay camera: the last shot of two or more, hit by a player on the winner's side. It is a smash when the ball's class is the smash's. The △ smash kind and dives do not count.
- Won rally shot: lead-in of 62 frames over the swing, then the hit's 2→6→1 ramp. The cut comes 15 ticks after the shot. This is unchanged from B996.
- Won smash: lead-in of 120 frames over the swing, a steep curve (30, 7), and nothing slowed from the smash on.
- No marked shot: the first drawn tick is 20 ticks before the last shot. After a shot, that is after the shot ahead of it. In a one-shot point it is 20 ticks before the point's end, after the serve. Then 101 ticks at half speed.
- A replay asked for with □ or △ is unchanged, at full speed.
- The ramp is computed with the EE FPU's chop (`hst_sim::ps2` add, sub, mul and div). In plain f32, 59 + 0.999999 rounds to 60, so the smash's first tick would be 61 frames instead of the spec's 60.

Reproduced (before): the new frame-loop test `each_kind_of_replay_slows_as_the_original` (`crates/hst-play/src/play/replay_camera/feel.rs`) failed on main's pacing. A won smash with a 20-tick swing showed 3 frames on its swing's first tick. The original's row gives 6. Then the rally hit's ramp followed. Capture: `context/b1011/run2/before-feel.txt`.

After: the test passes. It runs 10 forced replays in a bot match of characters 3 and 6:
- 6 won rally shots.
- 2 smashes. Swing 13 gives 9 frames ×5, then 6, 4, 2. Swing 20 gives 6 ×7, then 5, 4, 3, 2.
- 2 unmarked replays, each 101 ticks at 2 frames.

Why characters 3 and 6: in bot matches of characters 6 and 1 (the existing app in `feel.rs`), 20 forced replays were all points won by the last shot. A probe over 8 pairings found that 3 vs 6 has all three kinds early.

Unit tests in `replay_pace.rs`:
- A smash at swing 2 gives frames 60, then 10.
- A smash at swing 16 gives 7 ×6, then 5, 4, 2 ×7.
- The half-speed replay and its start.
- The ramp's ease.

The existing B996 and B997 tests still pass: `tools/check.sh -p hst-play replay` gives 39 passed.
