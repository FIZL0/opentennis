# B903 — ceremony camera glides between ticks

The winners' ceremony camera (the clip, then the orbit behind the result page) was set once per 60 Hz tick, so it
judders on 120/144 Hz displays.

## What advances the ceremony

Not `Time<Fixed>`: the match's fixed clock is stopped (timestep 2^20 s) once the tail/ceremony starts. The ceremony
ticks from the result screen's own accumulator in `match_stats::step` (`Screen.acc += delta·60`, one tick per whole
unit). That struct is private to `match_stats.rs` (not this task's file), so `ceremony::show` keeps its own
accumulator beside it (`between`): it adds the frame's delta·60 and subtracts the ticks it saw `Ceremony.t` advance.
Whether the frame's ticks ran before or after `show`, `t + fraction` names the same moment, so the system order
between `step` and `show` doesn't matter. The fraction is kept in 0..2 (above 1 when `show` reads before a due tick
ran, so no time is lost; the camera then blends between t+1 and t+2) and resets when a new ceremony starts. The
displayed moment never passes the clip's last frame, so the cut to the page's camera stays a cut.

## Blend

`view_between(s)`: eye and FOV lerped, rows → quaternion slerp between tick t and t+1; the orbit is evaluated at a
fractional k (`orbit` takes f32 now). No blend across the cut from the clip's last frame to the page's camera.
Cosmetic only: `tick`, the RNGs and the ceremony's length/timing are untouched.

Test: `camera_between_ticks` (accumulator at 144/120 Hz, tick before/after read, read before a due tick, hold, reset; orbit half-step).
`tools/check.sh -p hst-play ceremony` passes.

## Not verified / not 1:1

- Not watched at 144 Hz on a real display: this run is unattended and a still `--shot` can't show judder; the glide
  rests on the unit test and the blend's construction.
- The display trails the ticks by up to one tick (it shows tick t → t+1 as the accumulator crosses), the usual cost of
  interpolation; the original runs at 60 Hz, so nothing to match there.
- While no tick comes for longer than a tick (a stall, or the page opening: `Screen::opened` resets its accumulator)
  the camera can run up to two ticks ahead of the ceremony, then holds until the ticks catch up: a brief hold, no jump
  back.
