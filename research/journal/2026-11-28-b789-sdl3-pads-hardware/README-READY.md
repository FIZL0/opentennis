# B789 — Desktop pads on SDL3, live check on hardware

## Task

B788 moved desktop controllers to SDL3. Its live check used uinput stand-ins, not real pads (journal 2026-11-28-b788-sdl3-gamepads).

B789 checks on real hardware that:

- the Steam Controller and two GuliKit pads each get exactly one seat, both when the game is launched from Steam and when it is launched outside Steam;
- a non-Steam pad plays with Steam fully closed;
- rumble plays.

## What was found (2026-11-28, unattended run)

Ran `HST_PADS_SECS=3 cargo test -p hst-base --lib sdl_pad::tests::live -- --ignored --nocapture`.

- SDL 3.4.20 reported 0 joysticks.
- Only the Steam Controller's USB receiver (28de:1304, five Valve HID interfaces) was present. The controller itself was asleep. No Steam virtual pad showed in `/proc/bus/input/devices`.
- No GuliKit was plugged in.
- Steam was running.

So nothing could be checked. A person must wake or plug in the pads. The same person must press buttons on each pad, and must close Steam for the no-Steam case. This task is blocked waiting for that person.

## Next session (once the person says ready)

1. Run the live test with `HST_PADS_SECS=20`, while the person presses on each pad. Do this inside Steam and with Steam closed.
2. Play a match with each setup.
3. Check rumble.

## Not verified / not 1:1

Everything in the task is unverified: one seat per physical pad (in and outside Steam), the non-Steam pad with Steam closed, and rumble. The reasons: the Steam Controller was asleep, no GuliKit was connected, and an unattended run has nobody to press buttons or close Steam.
