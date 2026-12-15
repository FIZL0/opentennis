# B1145 - ball looked dim on court 9

## Report

A match on iOS 2.5.0 (court 9, HD texture pack on, shading off, shadows low, 67% scale) showed the ball darker than the original. Bug report: `context/notes/uploads/20261211-172832-bug-report-20261211-222819.zip`.

## Reproduction

Desktop, with the report's settings. The original's ball core on court 9 was about RGB (226,179,67). Ours was about (180,136,49) with the HD pack and (197,150,53) without it. A static scene object near the ball matched between the two (original (175,155,47), ours (180,161,45)), so only the ball differed.

## Ruled out

- Glare.
- Fog (full strength near the ball).
- The ball outline.
- Frame persistence. The original also keeps 25% of the last frame.
- The HD ball texture. It has the same brightness and format as the disc's, and the non-HD ball was dim too.
- The sun-shade scale (about 0.9-1 for the ball).

## Cause

The ball's light was the court light row's RGB times two fixed factors: ambient 0.832 and light 0.5824. Those factors were taken from court 4, where the row RGB is 1 and the models' ambient factor is 0.8, so they only held there. RAM dumps of the original on courts 4, 9 and 10 show no ball light block at row RGB times 0.832/0.5824 on court 9 or court 10.

## Fix

`crates/hst-base/src/gs.rs`, `ball_light`: the ball's ambient is now the models' ambient (from `model_light`) times 1.04, and its light is that times 0.728, with no second light. On court 4 this gives exactly 0.832/0.5824, so nothing changes there. On court 9 (models' ambient 0.99, tinted row) the ball is about 1.25 times brighter. New unit test: `ball_light_follows_the_models_ambient`.

## Check

After the fix, court 9 with the HD pack has a median ball core of about (221,179,66). The original's range is (213-226, 170-179, 59-67). Side-by-side crops are in `context/b1145/cmp-after.png`: top row original, middle before, bottom after. They match by eye.

Court 10 cross-check: the original's ball is about (200,176,69), dimmer than ours under the old rule (about (212,203,93)). The new rule predicts that direction (factor 1.22 against the row RGB, versus 1.41 before).

## Not verified / not 1:1

- Courts other than 4, 9 and 10 were not checked by eye.
- The 1.04/0.728 split between ambient and light was inferred from the old constants. Only their sum was fitted, against two courts.
- The original's actual ball light block was not found in RAM.
- Court 10 was not re-shot after the fix.
- Measured only on desktop Vulkan, not on iOS.
