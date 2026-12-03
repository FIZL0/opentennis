# B860 — the alternate camera's fade leaves the eyes visible

## Cause

- `alt_camera::fade` (`crates/hst-play/src/play/alt_camera.rs`) took a list of the human's GS materials once, when
  the fade began (every material under the figure's entity), and only ever faded that list.
- Any material that came under the figure later kept its full alpha: a part spawned after the fade began, or a draw
  whose `MeshMaterial3d` was swapped to another handle (a face/eye draw, for example).
- At full fade the body is at half alpha (the original's fade goes 1 → 0.5 over 5 ticks), so a full-alpha eye draw
  showed through the back of the see-through head.
- I could not pin down which system swaps the eye draw in a normal match. Eye blinks are a UV offset on the same
  material (`character::uv_offsets`), so they are not the cause. The fix covers any late material, which is the case
  the task named.

## Fix

- Each tick while faded, the fade looks up every material drawn under the human's figure again (`drawn_by`) and fades
  them all (`fade_drawn`).
- A material seen for the first time is remembered with its own alpha and key, then drawn at fade × its own alpha,
  blended.
- A remembered material that is no longer drawn under the figure gets its alpha and key back at once.
- When the fade ends, everything gets back what it had. The B693 rule stays: only modulate and blend are restored;
  the mirror is kept as it is now.
- Draws "outside the figure": none found. Second draws (TEST 20..29) and seat parts are spawned under the rig,
  handicap weights under its joints, and split-view twin copies wear the original's material handle, so walking the
  figure covers them all.
- Cost: one walk over the figure's descendants per frame, only while faded.

## Check

- Test `alt_camera::tests::the_fade_takes_every_draw_the_human_has_now` (no ISO needed). It fades a figure, swaps the
  eye entity's material to another handle, and spawns a new part under the head mid-fade. It asserts that every
  material under the figure is faded and blended (the new eye draw by its own alpha: 0.75 → 0.375), that the
  swapped-out material is back to full alpha and unblended, and that the fade's end restores everything.
- `tools/check.sh -p hst-play alt_camera`: 8 passed.
- `--shot` (`tools/shot.sh`, scratch `HST_DATA` holding `camera.txt` = close, `--play --chars 6,1 --pads -,k,-,-`,
  frames every second via `HST_KEYS`). Images are in `context/b860/run1/`, the crop in `cropsheet.png`. The human,
  seen from behind while faded, shows hair and headband through, and no eyes.
- Runs 2–5 (singles, court 1) never caught a full fade: the idle human loses every point on aces wide of them, and
  scripted shot presses did not produce a rally.

## Not verified / not 1:1

- The full-fade `--shot` from behind is from a doubles match on a test setup whose court did not load (grey ground),
  not a singles rally. No singles frame at full fade was caught (reason above).
- No before/after shot pair. I did not reproduce the eyes showing with the old code in a shot, so the shot shows only
  the fixed state. The test is what proves late materials now fade.
- Not compared against the original in PCSX2. This is presentation only (PLAN: it has to feel right), and the fade's
  alpha curve is unchanged.
