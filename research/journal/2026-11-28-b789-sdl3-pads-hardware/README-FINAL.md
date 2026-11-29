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

## Result (2026-11-29)

The person tested the SDL3 desktop build (main at 254fd65b) on the real pads by hand. The pads were the Steam Controller and GuliKit pads. They launched the game in and outside Steam, with Steam closed, and checked rumble. They reported "it works".

No code change was needed. B788's SDL3 pad code stands as is.

## Not verified / not 1:1

The hardware check was done by the person by hand, not by an agent run. The ignored sdl_pad live test was not run with real pads in an agent session, so there is no logged seat-count output. The evidence is the person's report "it works".

Controller handling is ours (desktop input), not a port of the original, so nothing here is 1:1 with the PS2 game.
