# B1096: no keyboard or button hints in a match on touch builds

## Bug / reproduction

On a touch build (phone apps, or desktop with `HST_TOUCH=1`) a match still drew:

- the bottom key-hint bar (Move … Esc Pause) on every frame,
- the instant replay's button chips: "Space Replay" after points (the Replay button on the touch pad is the cue), Skip / Change Camera during replays,
- the change-camera hint ("C Change camera") at match start.

User decision: no hints on mobile. The touch pad's own Replay button and Camera pill are the cue.

Reproduced before the fix:

- Captures: `context/b1096/before/`, contact sheet `context/b1096/before_sheet.png`.
- Build: release build of the base code (dc9ed567).
- Script: `context/b1096/run.sh`, which sets `HST_TOUCH=1`, runs keyed-P2 doubles (`--pads -,k,-,-`), never presses a key, at 960×720, one shot every 2 s from 4 to 60 s.
- Seen: the key bar on every frame, "C Change camera" at 4 s, "Space Replay" chips after several points.

## Cause

- `legend.rs` started the last-used input device as the keyboard (`Last::Keys`) on every build, so before the first touch a phone drew keyboard chips.
- `key_hints.rs` hid its bar only after a touch, not from the start.
- The replay chips and the camera hint had no touch-build check at all. Touch drew PlayStation-symbol chips instead.

## Fix

- `legend.rs`: new `touch_build()` (touch pad on: phone OS, `HST_TOUCH`, or `mobile()`, a browser played by touch). New `Last::start(touch)` makes touch builds start as Touch.
- `key_hints.rs`: `shown` takes a touch-build flag and is off on a touch build.
- `instant_replay/hints.rs`: `on_build` drops the Ask / Skip / Camera chips on a touch build. The gold Replay marker still shows, since it is not a button hint.
- `camera_hint.rs`: `allowed(setting, touch_build)`.
- The B1093 loading-screen chip pre-bake is skipped on touch builds too.
- Desktop keyboard and pad hints are unchanged.

## Tests

- `hst-play` `hints::tests::a_touch_build_draws_no_chips`
- `hst-play` `camera_hint::tests::none_on_a_touch_build`
- `hst-play` `key_hints::hints_follow_the_bindings_and_the_keyboard` (touch build and `Last::start` asserts)

All pass.

After the fix, `context/b1096/after/` (contact sheet `context/b1096/after_sheet.png`) was captured with the same script: no key bar, no Replay chip after the points, no camera hint.

## Not verified / not 1:1

- No replay was actually played in the shot runs (nobody asked for one). The absence of Skip / Change Camera chips during a replay is proven by the unit test only.
- Not run on a real phone (iOS / Android). Desktop with `HST_TOUCH=1` stands in.
- A desktop with `HST_TOUCH=1` now shows no hints even after a key press, since a touch build is treated as a phone.
- Front-end / presentation work, so no comparison with the original is required.
