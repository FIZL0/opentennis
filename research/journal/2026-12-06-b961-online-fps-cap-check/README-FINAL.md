# B961: online matches and the fps cap: re-checked, already fixed by B959

## What was asked

- Online matches ignored the fps cap. B958 saw "fps cap 120" yet ran at 240 fps.
- Make the limiter apply online as offline.
- Check: local host and join with the cap at 60 and 120, and `HST_FPS` on both. Measured fps sits at the cap.
- Netplay and rollback tests pass.

## Reproduction

- Reproduced: no.
- On current main (commit 92755a44) the bug does not show.
- B959 (commit b4b5e750, journal 2026-12-06-b959-online-fps-cap) already found and fixed the cause.
- Cause: `hst net … --play` built its match's graphics from default flags (uncapped, vsync on). It also read settings.txt over the command line.
- B958's "fps cap 120" lines were its offline runs. Its online runs logged "fps cap 0".

## Check run

- Release build of main, 240 Hz desktop. Script: `context/b961/run.sh`. Outputs: `context/b961/recheck-60` and `context/b961/recheck-120` (git-ignored).
- Host: `hst net host doubles --bots --relay off --play <iso> --fps N --no-vsync --windowed --games 4`.
- Join: `hst net join <code> --relay off …` with the same flags.
- `HST_FPS=1` and mashed pads on both. 40 s per run.
- `--fps 120`:
  - Host and join both log "fps cap 120".
  - Every 5 s window: mean frame 8.33 ms (120 fps), p99 ≤ 8.48 ms, 1% low 117–119 fps.
- `--fps 60`:
  - Host and join both log "fps cap 60".
  - Every 5 s window: mean frame 16.67 ms (60 fps), p99 ≤ 16.83 ms, 1% low 59–60 fps.

## Tests

- `tools/check.sh -p hst-play netplay`: 49 passed.
- `tools/check.sh -p hst-play rollback`: 9 passed.

## Code

- No change.
- The frame limiter (`graphics.rs` `limit` / `limit_present`) has no online-specific path.
- `netplay.rs` and `rollback.rs` don't touch the graphics settings.

## Not verified / not 1:1

- Online matches started from the menus' lobby, with the cap set in Settings, were not run. Driving two lobbies unattended is heavy. By the code, they pass the menu settings' flags, which carry the cap.
- Phones not tested: no device attached. The phone apps use the same limiter.
- With vsync on, not re-run. Mailbox vsync caps at min(cap, refresh) by the same limiter.
- Nothing to compare against the original: the frame limit is a remaster setting.
