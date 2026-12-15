# B1133: slow-motion debris draw between ticks

## Task

B1132 found that in an instant replay's slow motion the game shows dive clods and grass blades part of the way between ticks, and added `Feet::between` in hst-sim. The app's debris draw still held the clods still on the in-between frames. The task was to draw them with `Feet::between` while a replay is in slow motion.

## Reproduced

Yes. The new test `play::foot_fx::tests::slow_motion_draws_clods_between_ticks` (in `crates/hst-play/src/play/foot_fx.rs`) fails against main's draw behaviour, which always draws the tick's debris:

```
assertion `left == right` failed: drawn height half way between the ticks, left: -0.5, right: -0.75
```

To get the "before" run, the new test was run with the draw's selection function reduced to main's behaviour, since main had no such function.

After the fix, `tools/check.sh -p hst-play foot_fx` passes: TESTS PASSED, 2 tests.

## Fix

- `FootFx` keeps a copy of the last tick's feet while a replay shows (field `last`, not serialized). A network resync just falls back to holding still for that tick.
- `draw_bits` on a slow-motion frame draws `last.between(now, Time<Fixed>::overstep_fraction())`. Slow motion means virtual time running slower than 1x, the same test the tornado draw uses. The draw uses the last tick's group count, so a group thrown at the next tick shows from its tick on.
- Otherwise `draw_bits` draws this tick's debris, as before.
- New helper `shown_debris` picks the debris to draw; `bits` now takes the debris to draw.

Like the app's other in-between draws (camera, ball spin), slow-motion frames show last tick to this tick. So while slow, debris is drawn one tick behind. At full speed it draws the current tick as before.

## Changes

- `crates/hst-play/src/play/foot_fx.rs`: the `last` copy, the slow-motion branch in `draw_bits`, the `shown_debris` helper, and the new test `slow_motion_draws_clods_between_ticks`.

## Not verified / not 1:1

1. Not compared on screen against the original in PCSX2. This is presentation only. The blend itself is B1132's, checked against the recording within 2e-6 m.
2. Blades: there is no slow-motion recording. Whether the game blends their turn rows and when they vanish between ticks is unverified. `between` blends place, speed and size only.
3. The slow-motion frames draw one tick behind, as described under Fix. This is the same as every other interpolated draw in the app.
4. A group dropped at the next tick (the oldest of three goes and the rest shift) pairs slots by index, as B1132's `between` does.
