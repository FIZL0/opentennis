# B941 Sakuragaoka (court 4): the passing ball's shadow and direction — FINAL

User report (2026-12-05): the stage's soccer ball (trigger type 15, the passing ball) had a broken shadow and bounced off in the wrong direction. Mid-task the user added: "it has 2 shadows. it thinks its as tennis ball shadow directly below".

## Reproduced
- Original: `tools/pcsx2.sh` + `research/journal/2026-10-08-b24-court-events/scripts/b24d_ends.py 3 9` (scratch 9: change of ends next), then `scripts/b941_shots.py arm 9 <lcg> 8` (pokes rand()'s state so the change of ends rolls a route; the poke→route map is not repeatable between runs, so a loop retries pokes until the wanted route; saves scratch 8 as the ball starts) and `b941_shots.py shots 8 <dir>` with PCSX2 at HST_SPEED=0.02 (screenshots named by the ball's animation frames, plus the camera as HST_EYE). At 0.02× screenshot.sh copies some PNGs half-written; they were recopied from the copy's snaps dir afterwards (context/b941/fix.sh).
- Ours: new dev switch `HST_PASSING_BALL=<route 0–3>` rolls the ball along that route at the match's first tick; shots with `tools/shot.sh … --play --court 4 --pads -,-,-,- --shot-at <s>` through an HST_BIN wrapper with the original's HST_EYE and HST_WEATHER=0 (ball frame ≈ 60·s).
- Before (context/b941/crop_r0_f100_orig_before_after.png, middle): two shadows under our ball, the small dark spot straight below (the model's own shadow, the only one the original draws) plus a larger soft sun shadow-map shadow offset along the sun. With the ball bouncing, the offset shadow slides off at an angle, which reads as the ball bouncing the wrong way.
- Direction: routes 0, 1 and 2 compared frame by frame from the same camera (context/b941/orig_route{0,1,2}_grid.png vs ours_route{0,1,2}_before_grid.png): ours travels the same way in all three (0: across near the net right→left to the left flower bed; 1: along the far baseline left→right to the umpire's chair; 2: from the back fence to the near-left line judge). The sim's route placement was already bit-exact against recordings of all four routes (`passing_ball_matches_the_game`, unchanged and passing). No direction change made.

## Fix
- `hst-base` `shadow::NoSunShadow`: a rig whose model draws its own shadow; its meshes never cast into the sun shadow map at any Shadows setting. The passing ball gets it at spawn (`play/npcs.rs`); test `no_sun_shadow_meshes_never_cast` (fails without it).
- `npc::Trigger::roll_off(route)`: the change of ends' roll-off placement moved into its own function (same floats; replay and passing-ball tests bit-exact), used by the roll and by the dev switch.

## After
context/b941/crop_r0_f100_orig_before_after.png (right): one shadow, the small spot under the ball, as the original. Route 1 mid-pass: context/b941/crop_r1_f140_orig_before_after.png.

## Not verified / not 1:1
- Route 3 not captured side by side (it shares the placement rule with 1 and 2, both matched, and is bit-exact in the sim test).
- Positions compared by eye from the same camera; ours sits a few pixels off the original (16:9 window vs 4:3, frames matched only to ±8).
- The model's own spot looks a little softer/smaller than the PS2's (rendering, by eye).
- Our shots of the ball were taken with the dev switch at a match start, not at a real change of ends (same sim code path for the placement; the change-of-ends roll itself is covered by the recorded test).
- Noticed, not this task: with HST_EYE the players' "COM" markers show mirrored in our shots.
