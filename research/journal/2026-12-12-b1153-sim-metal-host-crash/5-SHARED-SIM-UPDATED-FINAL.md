# B1153: shared simulator updated to the fixed x86sim build (2026-12-29)

Follows 4-FIX-WORKS-READY.md.

## Decision

- The person chose (2026-12-29): update the simulator for all projects now, with the test build. Done the same day.

## Shared install

- The shared install was no longer 0.12.9 or 0.13.3. It was 0.18.0, updated in place on 2026-12-21. The folder is still
  named `releases/0.12.9`.
- It is now 0.18.0-123-g3a5caf90 (Darling 21ef62b5975d19f3). This is the same AppImage tested in the lab, sha256
  `4937292a131e52f1294bd40df9107f15177f9db124770eaafed71dbedcad7b5f`.
- The first start re-pointed `~/.local/share/x86sim` to `app/0.18.0-123-g3a5caf90`.

## Before the fix: the check fails on main (main's code d4a45396, shared 0.18.0, device `hst`, cold Metal cache)

- The screenshot is black (brightness 0) at about 30 s and later.
- metalhostd logs "guest exception 8 at pc 0x1e6745e94". The app aborts with "Connection to SimMetalHost ... was lost:
  XPC_ERROR_CONNECTION_INTERRUPTED".
- The trap came later than 30 s after the launch command returned, or about then. A check at 30 s showed only black and
  no trap line yet. Wait 60 s before judging a launch.

## After (same game build, shared 0.18.0-123, caches moved aside each time)

- `HST_SIM_WAIT=60 tools/ios-sim.sh all`: exit 0, 94 s, title screen. No trap in the exit or translator logs.
- Two more cold launches: title screen, no trap.
- A fourth launch (warm cache), then a tap at 603 1311, reached the main menu. The menu was looked at.
- So 0 of 4 launches trapped.

## iFizBox on the new build

- iFizBox booted its device. `ifizbox.com` showed in Safari. The Lite app launched. A tap on the Changes tab worked.
- Its device sweep, recording and hub view were not tried.

## Notes

- Tap coordinates are portrait pixels (1206x2622) even when the shot is landscape. A landscape coordinate missed.
- One `x86sim terminate` got no answer in 60 s after the second cold launch. The next launch worked, and a later
  terminate answered at once. The cause is not known.
- Rollback: `~/.local/share/simbox/home/engine/x86sim/x86sim-0.18.0.AppImage`. Copy it over
  `current/x86sim.AppImage` with all devices off, then run it once.
- Releases v0.19.0 and later contain the fix. The newest is v0.23.0, from 2026-12-29. This was checked with GitHub's
  compare view, not run here. The test build stays installed because the person chose it; the hub can offer the newer
  release.
- The lab `~/.cache/b1153` was deleted. No game code changed.

## Captures

`context/b1153/run5/` (git-ignored): `before-0180`, `after-all`, `after-2`, `after-3`, `menu`, `ifizbox-*.png`.

## Not verified / not 1:1

- No match was played on the simulator.
- v0.23.0 was not tried.
- iFizBox's device sweep, recording and hub view were not tried.
- The unanswered `terminate` is not explained.
- Not compared with Apple's simulator.
- iFizBox's docs still pin v0.12.9 for a fresh setup. A fresh setup from those docs brings the bug back.

## Next

- B1177: `all` reads the new exit log (`opentennis.<pid>.log`).
- T167 no longer waits on this.
