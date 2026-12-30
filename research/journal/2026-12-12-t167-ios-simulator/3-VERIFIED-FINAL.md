# T167 iteration 3: verified on the desktop simulator

Date: 2026-12-30.

## What changed since iteration 2

Iteration 2 was blocked by a black screen from the Metal host crash. B1153 fixed that: the x86sim build now used is
the one with x86sim#806. B1177 made `all` fail when the game dies after the launch, reading the simulator's exit log.

## Verified end to end

No Mac involved. At commit 9ec3c7aa:

`HST_SIM_WAIT=60 tools/ios-sim.sh all context/ios-sim.png` exited 0. It ran build, install, iso, run, shot and log.
The build's last step reported 1m 42s.

The shot is 2622x1206 (landscape). It shows the game's own title screen: the Open Tennis logo over a court, "Tap to
start", and the version "v2.5.2 - 9ec3c7a".

The app log at 50 s: 60.0 fps, slowest frame 17.8 ms, 233 MB memory. No crash or exit reported. These are desktop GPU
numbers and say nothing about the phone.

`stop` was run afterwards.

## Docs

The AGENT.md rule and the GUIDE.md how-to were already in place. Only the screenshot size wording was corrected.

## Not verified / not 1:1

- Sound on the simulator. `HST_AUDIO=1` was never tried; runs are silent by default.
- Anything past the title screen in this run.
- Signing and a real install, GPU performance and game controllers. The simulator can't stand in for these; use the
  iPhone 15 Pro (`tools/ui-15.sh`) and say why.
