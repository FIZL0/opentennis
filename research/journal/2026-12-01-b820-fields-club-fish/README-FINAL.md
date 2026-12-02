# B820 — Fields Club: the fish hanging above the waterfall

User 2026-12-01: on Tennis Fields Club a fish floats in mid-air in front of the waterfalls.

## What the fish is
- Tennis Fields Club is a court mod (`gag_c06_canada`) made from Hot Shots Tennis: Get a Grip (PSP) court 06,
  exported by `export_getagrip_courts.py` in ../opentennis-mods. It isn't on the HST disc, so there is no PCSX2
  shot to compare with; the "original" here is Get a Grip's data.
- The fish is Get a Grip's salmon gimmick (folder `gi09_Salmon`, motions Swim and Jump). Its escape-gimmick row:
  route 2, lifetime 60 frames, standard direction 30.
- The exporter put every escape gimmick at its route's first point, looping its resting motion. For the salmon
  that is Swim, at 0.48 m: about 1 m above the river (water surface at -0.5 m), in front of the waterfalls.

## What Get a Grip does
- The salmon only exists while it leaps. Its Jump (2.0 s) carries the leap: the root goes from about 0.8 m below
  the route point up to about 3.1 m above it, and ends about 1.95 m below, i.e. under the water.
- The csv's 60-frame lifetime at 30 fps is exactly that 2 s.

## Fix
- opentennis-mods commit 6af8946 (pushed): `LEAP = {"Salmon": "Jump"}` and `LEAP_EVERY = 12.0` in the exporter.
  A gimmick listed there gets one looping clip: the Jump once, then a STEP scale key hides the instance (scale 0)
  until 12 s, then it repeats.
- Re-exported court 6 only. Only `gimmick.glb` and the informational `gimmicks` line in mod.json changed;
  court.glb and sky.glb are byte-identical.
- mod.json version 2 → 3, by hand (published-mod rule). Installed copies only refresh once the pack is re-uploaded
  to the mod store.
- No game code change: HST's court-mod player (hst-base `court_mod.rs`) already plays STEP and scale channels and
  loops each gimmick clip on its own length. Gimmick clips run on wall-clock time; they never touch the sim RNG
  or match timing.

## Check
In-match `--shot` sequence: `tools/shot.sh --play --singles --court-mod …/gag_c06_canada`, HST_WEATHER=0, fixed
HST_EYE looking at the river, a shot every 0.4 s for 13 s. Files in `context/b820/run1/` (sheet.png, compare.png).
- Before: the fish hangs still above the water.
- After: it leaps up out of the river and dives back under in about 2 s, is hidden about 10 s, and leaps again
  12 s later.

## Not verified / not 1:1
- When the salmon leaps in Get a Grip: the program turns escape gimmicks off (the csv has no interval). HST has no
  trigger for them, so 12 s is our choice, not checked against Get a Grip; it needs PPSSPP footage of court 06.
  Follow-up task B827.
- Whether Get a Grip also moves the salmon along its route (route 2's second point is about 9 m sideways and 0.9 m
  higher; the csv speed is 0). Ours leaps in place at the first point with the Jump's own arc.
- Get a Grip is compared only through its data, not side-by-side shots: it's a PSP game, not runnable in PCSX2.
- The court's train (escape gimmick, route 1, lifetime 500) still stands at its route's first point looping its
  motion. Not touched (out of view in a match).
