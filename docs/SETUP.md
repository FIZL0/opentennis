# Setup

## Changes outside the repo

Tasks that changed something on the desktop outside this repo, so a fresh setup can match it. Newest first.

### B1153: x86sim build with the Metal host fix

- Changed: the shared x86sim AppImage at `~/.local/share/simbox/home/engine/x86sim/current/x86sim.AppImage` went from
  x86sim 0.18.0 to the CI build 0.18.0-123-g3a5caf90. `~/.local/share/x86sim` is re-pointed by x86sim itself on the
  first start.
- To get the same: any x86sim release from v0.19.0 on contains the fix. The build above is the same one from x86sim's
  CI, tested on 2026-12-21.
- Why: the simulator's Metal host (`com.x86sim.metalhostd`) crashed on a cold Metal cache (x86sim#765). Fixed by
  x86sim#806.
- Without it: a cold launch shows a black screen, and the app aborts with "Connection to SimMetalHost ... was lost".
- Shared: every project that uses the simulator (simbox, opentennis's `tools/ios-sim.sh`, iFizBox) uses this same
  install.
- Rollback: copy `~/.local/share/simbox/home/engine/x86sim/x86sim-0.18.0.AppImage` over `current/x86sim.AppImage`
  with all simulator devices off, then run it once.
