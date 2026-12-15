# B1168 - ball dark again

## Report

After B1145 (the ball light rule in `gs::ball_light`), the ball looked right on court 9, the court B1145 was reported on. Court 7 still looks dull.

## Reproduction

On main, court 7, clear weather (`HST_WEATHER=0`, `tools/shot.sh ... --court 7 --stage 7`). Our ball core is about (188,175,67), (179,166,66), (176,162,62). The original (PCSX2) is about (234,226,87) and (236,225,94). Ours is about 25-30% duller. Shots: `context/b1168/main-c7` (ours) and `context/b1168/orig-c7` (original). Side by side: `context/b1168/c7-cmp-before.png`.

Court 9 is fine on main. Its ball blobs sit at about (206-233,155-194,54-92), the same range as B1145's after-fix shots (198-245,157-208,51-104).

Court 10 is close on main: ours about (189-202,180-192,68), the original about (202-216,191-195,71-78).

## Why B1145's check missed it

B1145 shot court 9 only. Courts 4 and 10 were not re-shot after the fix, and court 7 was never shot.

B1145's rule scales the ball by the models' ambient factor of the court's light row. That factor is low on court 7 (0.53, against 0.99 on court 9 and 0.8 on court 4). So the ball dropped to about 0.66 of its old brightness there. Only courts with a low models' ambient show this.

## What is known about the original's ball light

- The original's ball light block was not found in RAM under any per-court scale. No 0.832 or 0.5824 floats show up on courts 4, 7, 9 or 10. B1145's court 4 factors were a fit to shots, not values read from memory.
- The court light block and the models' light block are there. On court 7: court colour 0.574, court ambient 0.555; models' colour 0.339, models' ambient 0.499.
- Estimated original ball scale (ball is about the light row RGB times s), from matched shots: court 4 about 1.25, court 7 about 1.2-1.3, court 9 about 1.75, court 10 about 1.26.
- Candidate rules:
  - The models' ambient (B1145's rule). Fails on court 7.
  - The models' ambient plus the models' colour times the sun direction's x component. Also fails on court 7, where the sun is nearly overhead.
  - The court's own ambient plus colour (the court light row's factors, with diffuse 1 on the unlit path). This gives about 1.2 on court 4, 1.2 on court 7, 1.82 on court 9 and 1.44 on court 10. It fits courts 4, 7 and 9, but is about 14% too bright on court 10. The slot-5 GS dump of P17 shows the ball on the models' block on court 10, so that rule may not be right either.
- No single rule is proven yet.
- Live pokes of the light blocks in PCSX2 raced the game's per-frame rewrite and proved nothing.

## Next

Filed as B1168a. Measure the original's ball on each court at one size: `context/b1168/scripts/moving_small.py` on the original shots, against ours downscaled to 796x448 (small shots per court). Pick the rule that fits courts 4, 7, 9 and 10 (and one more court), change `gs::ball_light`, then re-shoot courts 9, 7 and 10, with and without the HD pack.

## Not verified / not 1:1

- No fix landed in this part. `gs::ball_light` is unchanged.
- Weathers other than clear were not checked.
- The iOS/mobile shader was not checked.
- The HD pack was checked on/off on court 9 only.
