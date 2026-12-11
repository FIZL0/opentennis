# B1132: US dive debris in replay slow motion

## Task

B1131 left one US quirk out of the test. In `fixtures/b1131/us_dive_17010.bin`, one frame after a dive's throw (vsync 17030), the game fills a second group of clods while its group count stays at 1. The dive flag also stays up for several frames. The port threw a proper second group instead. The task was to port that quirk and add the window to the US test.

## Reproduced

Yes. Adding `us_dive_17010` to `a_us_dive_throws_the_games_clods` on the old code failed:

```
us_dive_17010.bin frame 20 (vsync 17030): debris differs; groups 2 [0, 0, 0] vs 1 [0, 0, 0]
```

The port had a second group because the dive flag was still up. The game's group 0 had also moved only a fraction of a step.

After the fix the same test passes: `us_dive_17010.bin: 2 throws, 439 bit-frames, 1398 in slow motion`. The other US and European recordings still pass.

## What it really is

It is not a second throw. It is the instant replay's slow motion around the dive. These are black-box findings from the recording. No decompile was read.

- No generator draws on the frames after the throw. The sound generator index and the C rand() state do not change, so the game threw nothing new.
- The "second group" in slot 2 is a byte-for-byte copy of group 0 as it was on the last whole tick. When two groups are up, groups 0 and 1 are copied to slots 2 and 3. The game keeps the last tick's groups there while it shows frames between ticks. The group count does not change, and nothing ages them.
- On each in-between frame, the shown debris is a linear blend j/n of the way from the last tick to the next one, where n is the number of frames per tick. The spans seen in this recording are 12, 12, 11, 9, 5, 2, 3 and 5 frames per tick, so the slow motion ramps back up. Position, speed and size all blend. A clod whose blended height reaches the court disappears on that in-between frame.
- The frame at the end of each span matches the port's ordinary one-tick step from the last whole tick, bit for bit.
- The dive flag stays up because the dive frame is shown several times in slow motion. Once in-between frames are recognised, gating the test's dive input on its rise is not needed.
- A rerecording (`context/b1132/run1/`) was byte-identical. This is deterministic game behaviour, not a recorder glitch.
- Several bit-exact blend formulas were tried. The best matched about 88% of values bit for bit, not all. Since this is how the replay looks rather than gameplay, the test allows 2e-6 m.

## Method

`fixtures/b1131/us_dive_17010.bin`, 80 frames, from US slot 5 with `FOOT_DEBRIS=dirt`. The test harness tracks the last whole-tick frame. A frame whose slots two groups up hold that frame's groups is an in-between frame. When a span ends, each in-between frame is checked against `Feet::between`: the same alive flags, with position and size within 2e-6 m. The debris comparison skips slots past the game's group count.

## Changes

- `crates/hst-sim/src/foot.rs`: adds `Feet::between(next, t)`. It gives the debris as slow motion shows it part of the way from one tick to the next. It pairs slots by index, and a group thrown at the next tick shows only from that tick.
- `crates/hst-sim/tests/foot_debris_fifty.rs`: the US test includes `us_dive_17010`, with the in-between handling above. The US test also asserts that the 17010 window checks more than 1000 slow-motion bit-frames.
- Follow-up B1133: the app's debris draw (`crates/hst-play/src/play/foot_fx.rs`) still holds the clods still between slow-motion ticks. It should draw them with `Feet::between`.

## Not verified / not 1:1

1. The in-between blend is within 2e-6 m of the game, not bit-exact (about 88% of values are exact). This is a presentation look, so there is no bit-exact chase.
2. Blades in slow motion: there is no recording. Whether blades blend their turn (rows 0..2), and when they disappear between ticks, is unverified. `between` blends only place, speed and size, and only clods disappear mid-span.
3. Whether the game draws the slots past the group count was not checked by eye. Two PCSX2 screenshot attempts landed about 260 frames late, after the replayed dive. The pictures are in `context/b1132/poke/`. Those slots hold the last tick's copy, and the port draws only live groups.
4. The app does not use `between` yet (B1133). The live replay still shows the clods stepping once per tick in slow motion.

## Files

- `crates/hst-sim/src/foot.rs`: `Feet::between`.
- `crates/hst-sim/tests/foot_debris_fifty.rs`: the US test includes `us_dive_17010`, with the in-between check and the bit-frame assertion.
- `research/journal/2026-12-11-b1132-us-dive-slow-motion/README-FINAL.md`: this entry.
- Follow-up: B1133, the app's debris draw uses `Feet::between`.
