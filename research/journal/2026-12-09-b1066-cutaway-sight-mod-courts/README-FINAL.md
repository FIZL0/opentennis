# B1066 — cut-away sight on custom courts

## Task

On mod courts, a post-point cut-away camera could sit behind a set piece and hide the players.
Seen on `gag_c16_tvstudio`, seed 1234, all-CPU singles: an orange set piece fills the view at
the "Space Replay" hint.

## Repro (before)

- Command: `tools/shot.sh` with `HST_REPLAY_EVERY=1 HST_WEATHER_SEED=1234 HST_CLIP=1560`,
  `--court-mod .../gag_c16_tvstudio`, chars 1,1, outfits 10,0, slot mods `oob_pc13_suzuki` /
  `opentee2_pc05_cj`, pads `-,-`.
- Frames `b_1441`..`b_1560` show an orange blob over the left half. Captures: `context/b1066/before2/`.
- The same match on stock court 4 is clear: `context/b1066/stock/`.
- Without forced replays the bug does not show: `context/b1066/before/`.

## Cause

Not scenery. A triangle-coverage test of the court's opaque and gimmick meshes found nothing in
view. An `HST_EYE` capture showed the layout court's ball kid standing at the cut-away eye, on the
mod's stage.

The cut-away is the replay's own post-point cut-away (B996). While a replay runs, `cull::Off`
holds (B995: nothing is hidden during replays), so B887's hiding of people in front of the lens
is off, and the ball kid's orange shirt fills the frame. In a live cut-away, B887 hides them.

## Fix

New module `crates/hst-play/src/play/cutaway/sight.rs`. On a court mod (`ReplaySight` has
triangles), each cut-away view is checked:

- B1062's checks: the eye must be inside the scenery ground plan, and the line from the eye to
  the player's chest must be clear of opaque triangles (new `ReplaySight::cut_away_blind`).
- While `cull::Off` holds, the court's people are also checked: each rig's joint box goes through
  `net_hide::in_front`.
- A view that is blind on its first frame, or for `HIDDEN_FRAMES` in a row, re-picks from its
  list, using the list's own deterministic counters, up to `TRIES`. If no pick can see, the match
  camera stays until the next point. `Director` gets fields `repick`, `hidden`, `given_up`
  (serde-default).
- Disc courts are not checked at all.

## Tests

- `replay_camera/cutaway_sight_tests.rs`:
  - a wall makes a cut-away blind;
  - the logged studio view, with a ball-kid box at its eye, counts as in front;
  - a disc-court match is identical with and without the check;
  - on the studio, no cut-away opens blind.
- `tools/check.sh -p hst-play cutaway` (19) and `sight` (9) pass.

## After capture

The same clip was rerun to `context/b1066/after/` (1560 frames). The log shows the swap: `cut-away shot 0x66
can't see player 0 on this court (Person, eye -2.0 -0.9 -18.1)`, then `cut-away shot 0x62 on player 0
instead`. Frames 1441–1560 are clear: a low shot of the player with the studio behind
(`context/b1066/cmp.png`, before on the left, after on the right). The brief called this a live cut-away; the one
seen is the replay's own post-point cut-away (the 'Space Replay' hint shows during the replay), so the people
check is the fix, and the scenery check covers the case the brief describes.

## Not verified / not 1:1

- The original's cut-aways have no obstacle check. This is our behaviour, and only on mod courts.
- A swapped cut-away changes which view reaction voices read at frame 5, and those draw the shared
  RNG. So on a mod court a voice can differ. Stock is unchanged.
- People boxes are sampled joints, so a thin person could slip through.
- On stock courts, a replay's post-point cut-away could in principle also stand in a person while
  `cull::Off` holds. That was not seen and is not handled.
