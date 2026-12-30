# B1177: `ios-sim.sh all` reports a simulator crash again (2026-12-30)

## Problem

- `tools/ios-sim.sh all` missed the simulator's Metal host crash. From 0.18.0-48 on, x86sim writes the "was lost" line
  to the device's `data/var/log/x86sim-exit/opentennis.<pid>.log`, not to the game log, so the check found nothing.

- Setup: x86sim 0.18.0-123-g3a5caf90, device `hst`. The crash was forced: `kill -9` on device `hst`'s own Metal host
  process 40 s after launch, during the `all` wait. Script: `context/b1177/crash_run.sh` (git-ignored).

## Before the fix

- The check fails on main (before the fix; script unmodified), run2: the app aborted at 2026-12-30T05:14:12Z with "Connection to SimMetalHost ...
  XPC service was lost: XPC_ERROR_CONNECTION_INTERRUPTED" in `opentennis.3235.log`. The game log had 0 "was lost" lines.
  `all` exited 0. It should exit 1.

## Fix

- `all` notes the UTC time just before the launch, reads the lines in `opentennis.*.log` at or after that time, prints
  them, and exits 1. Metal host message for "was lost"; otherwise "the game quit by itself after the launch".
- The game log is still checked, for x86sim builds older than 0.18.0-48.
- Each line's own timestamp is compared, not the file's date. Process ids come round again after a reboot, and the
  file is appended to (`opentennis.1792.log` holds exits from 2026-12-13 and 2026-12-20).

## Results after the fix

- Same forced crash (run6): exit line printed, Metal host message, exit 1.
- Healthy 60 s wait, with 30+ old exit logs in the folder (run7): exit 0.
- A made-up non-Metal exit line written to a new file `opentennis.99999.log` during the wait (run8): "quit by itself"
  message, exit 1. The file was removed afterwards.
- run3 is not evidence. After a killed Metal host, the still-booted device answered no install ("no answer in 120 s"),
  so `all` exited 1 at the install step. `tools/ios-sim.sh stop` first cures it.

## Not verified / not 1:1

- The crash was forced by killing the host, not the original cold-cache trap (fixed in the installed x86sim build).
- The game-log check for x86sim older than 0.18.0-48 was kept but not run.
- A real non-Metal quit of the game was not tried, only the made-up line.
- No game code changed. Captures: `context/b1177/` (git-ignored).
