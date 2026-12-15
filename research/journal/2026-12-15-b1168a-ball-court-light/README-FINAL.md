# B1168a - ball lit by the court's light

## Report

Follow-up of B1168 (journal `research/journal/2026-12-14-b1168-ball-dark-again/`): after B1145 the ball still looked dull on court 7, and on any court whose models' ambient factor is low. B1145's rule (`gs::ball_light`: models' ambient x 1.04 for ambient, x 0.728 for light) gave court 7 a ball scale of about 0.94 x the light row's RGB.

## Check on main (before the fix, fails)

- Method: `context/b1168/scripts/moving_small.py` (yellow moving blobs, mean of the brightest half) on the original's shots (796x448 PCSX2 snaps) and on ours (`tools/shot.sh` shots downscaled to 796x448). The stored copy of `moving_small.py` called itself instead of `find_small.py` (its `__file__.replace('moving.py', ...)` never matched), which is why B1168's `moving-small-c4.txt` was empty. A fixed copy was used.
- Court 7 on main (`context/b1168/small-c7`): ball blob mean (176,155,61); near-court balls (168,157,57), (170,164,62).
- Court 7 original (`context/b1168/orig-c7`): mean (197,183,69); near-court balls (232,226,99), (231,224,90), (234,230,92).
- Main is about 25-30 % duller: the bug as reported. B1168's by-eye cores agree: ours (188,175,67) and (176,162,62), original (234,226,87) and (236,225,94).
- Unit test `gs::tests::ball_light_follows_the_courts_light` fails on main: main gives ambient 0.832 and light 0.5824 on court 4; the test expects 0.7 and 0.5.

## Measurement: the original's ball per court

Light rows read from the disc's envir files (clear weather). Columns: RGB, court ambient, court intensity, models' ambient.

- c4: (1,1,1), 0.70, 0.50, 0.80
- c7: (0.941,0.941,0.902), 0.59, 0.61, 0.53
- c9: (0.745,0.588,0.549), 0.82, 1.00, 0.99
- c10: (0.863,0.839,0.839), 0.74, 0.70, 0.69

Original ball blob means: c4 (197,191,86), c7 (197,183,69), c9 (214,174,60), c10 (197,188,73). Divided by the row RGB and normalised to court 4: c4 1.0, c7 about 1.04, c9 about 1.5, c10 about 1.17.

Candidate rules, normalised to court 4 (c4, c7, c9, c10):

- Court ambient + court intensity (1.2, 1.2, 1.82, 1.44): 1, 1.0, 1.52, 1.2. Fits all four within about 4 %.
- Models' ambient (B1145): 1, 0.66, 1.24, 0.86. Fails c7, c9 and c10.
- Models' ambient + models' colour: 1, 0.49, 0.99, 0.73. Fails.

Absolute level, from ours-on-main against the original at the same size: original/main is 0.85 on c4 (rule 1.2/1.414 = 0.85), about 1.2 on c10 (rule 1.44/1.22 = 1.18), 1.16-1.4 on c7 (rule 1.28), and B1145 matched c9 at 1.75 (rule 1.82, +4 %).

B1168 thought this rule was about 14 % bright on court 10. That came from its by-eye scale estimate (c10 about 1.26). With the per-court blob measurement it fits court 10 within about 3 %.

Court 8 would separate the rules (ambient + intensity 1.19 against the models' ambient rule 1.03). It was tried on the original three times, but the scripted serve never put a ball in play in the captured frames (once stuck in the menu, once only the course intro, once P1 never served). It was not measured.

## Fix

`gs::ball_light` now returns the court's own light (`court_light`): RGB x court intensity as the light, RGB x court ambient as the ambient. No second light.

Test renamed to `ball_light_follows_the_courts_light`: court 4 (0.7 / 0.5), court 7 (sum 1.2 x RGB), court 9 (0.82 / 1.0 x RGB).

`tools/check.sh -p hst-base ball_light`: passed.

## After (same check, passes)

Clear weather, all-CPU match, our release build, shots downscaled to 796x448 (`context/b1168a/`):

- c7 without HD pack: ball blobs (212,196,79), (226,195,97), (219,207,98), (221,211,104). The far-court ball is small, so it is blended down. Original: (197-234, 175-230, 69-99). Crop sheet `context/b1168a/c7-cmp-after.png` (original / main before / fix after): main shows a dull ring, the fix a bright yellow core like the original.
- c7 with HD pack: (210,194,78), (215,199,88), far (220,214,90), (223,217,95). Bright yellow core with the HD texture's darker rim: `context/b1168a/c7-hd-after.png`.
- c9: fix (208,167,68), (217,174,69), (219,179,84); original (217,174,59), (217,181,63), (228,190,61); HD (214,190,88), (220,172,59).
- c10: fix (206,197,77), (203,195,80), (202,195,94); original (203,194,75), (206,195,69), (210,200,79), (219,210,77); HD (204,201,89), (197,192,86).
- Sheet: `context/b1168a/c9-c10-hd-after.png`.

"Without HD" means the runner's `HST_BG=1` (packs off). "With HD" means `env -u HST_BG`.

## Not verified / not 1:1

- The rule is a fit to shots of four courts. It was not read from the original's memory: B1168 found no per-court ball light block, and the original's code path was not traced.
- Court 8, the extra court that separates the rules, could not be captured: the scripted serve did not start a rally in three tries.
- Courts other than 4, 7, 9 and 10 were not shot.
- Weather other than clear was not checked. The ball now takes the court light's weather scale on its light term, as the court does; unverified against the original.
- In-shade ball (ambient only) was not compared separately.
- iOS/mobile shader not checked (same uniforms, no shader change).
- The HD pack's ball texture has a darker rim, so its core averages a little lower than the original's. Looks right by eye.
