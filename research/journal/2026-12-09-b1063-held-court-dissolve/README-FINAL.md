# B1063: held court in the post-point dissolve

Task B1063 is the dissolve from the court into the post-point player close-up. The user (2026-12-09) saw the
court keep playing live as it faded out: the player's reaction started on the court picture before the camera
changed. The fix makes the fade show a still picture of the court, held from before the reaction.

## Reproduced

- Frame-loop test `crates/hst-play/src/play/cutaway_dissolve/court_out_tests.rs` (bot match, needs the ISO) failed
  on main's code: "the dissolve out of the court draws a live court". Log: `context/b1063/before.log`.
- Release-build burst shots at the cut (`HST_KEYS shot=` every 0.05 s): `context/b1063/before/`, and
  `context/b1063/before-crop.png`. The near player stands up and swings the racket while the court fades.

## Fix

- `crates/hst-play/src/play/cutaway_dissolve.rs`: the copying pass that already held the close-up's last frame for
  the cut back now also runs while the court shows in the post-point phase. The cut into the close-up fades that
  held still picture instead of a live second camera.
- Removed: the second camera, its copy of the match camera, and the per-frame court view stepping.
- With no copied frame yet, the cut is plain (same rule as the cut back, B965). A copy left over from before the
  phase is not held.

## Finding during verification

- The first version held the frame from the tick before the camera change. The after-shots still showed the
  reaction's first pose on the held picture.
- Cause: the cut-away director picks the shot one tick before it takes the camera. The reactions start on that
  pick tick, which still shows the court.
- Second fix: the copy stops on the pick tick, and the held court covers the whole screen through that one tick
  (`PICK_HOLD = 1`). It then fades over the usual 14 ticks from the camera change, so the fade timing on screen
  is unchanged.

## Checks

- Unit tests pass: `out_of_the_court_holds_its_last_frame`, plus the updated B965 and B967 tests.
- Frame-loop test passes. It asserts that every pick fades a court copied before the reactions started, and that
  the live court never shows on the pick tick.
- After-shots: `context/b1063/after2/`, `context/b1063/after2-crop.png`, `context/b1063/before-after.png`. The
  crouched pre-reaction pose is held through the fade.

## Not verified / not 1:1

- Not compared against the original game in PCSX2. This is presentation, which only has to feel right (PLAN.md),
  and the task asked for a frozen court, not a match to a capture.
- Unchecked: whether the original's dissolve also holds the court from the pick tick.
- Cost: the copying pass now also runs during the court part of each post-point phase (about one to two seconds
  per point), one extra full-screen copy per frame. Performance not measured on phones.
