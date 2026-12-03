# B864 — Result screen: no popping while the camera circles the winner

User video (`context/notes/uploads/20261202-231530-Video_2026-12-02_23-14-56.mkv`) showed the result page's camera
circling the winner. Background meshes (the school building, trees on the school court) vanished for single frames and
came back, e.g. frames 239–241 and 119–121 at 60 fps. Culling and the eye-based hiding all run under the orbiting
camera, so the page needed its own hold on them.

## Problem

Culling and the eye-based hiding (court blockers with `clear`, eye-hidden set pieces, net hiding, crowd culling) all
run under the orbiting camera. The intro's `uncull` removed `cull::Off` every frame whenever its intro was not showing,
so it could drop a hold the result page had set.

## Change

- `crates/hst-base/src/cull.rs`: new `cull::hold(commands, want, held)`. Each holder (with its own `Local<bool>`) says
  whether it wants `cull::Off`. A count of holders keeps `Off` in the world while any holder holds it, so one holder
  letting go cannot drop another's hold. It logs "culling held off" and "culling back as set". New test
  `off_stays_while_anyone_holds_it`.
- `crates/hst-play/src/play/match_stats/ceremony.rs`: new system `uncull` holds `Off` while the ceremony resource exists
  (the ceremony clip and the result page after it). It lets go when the resource is gone. Registered in
  `crates/hst-play/src/play/match_stats.rs` (one line).
- `crates/hst-play/src/play/intro.rs`: the intro's `uncull` now goes through `cull::hold`.
- `Off` already makes every Cullable mesh unculled, and skips net_hide, court_mod clear_view/clear (blockers drawn) and
  npcs crowd culling. So no extra `NoFrustumCulling` was needed.
- `ceremony::uncull` runs after `ceremony::begin`, so the hold arrives on the ceremony's first frame.
- The page closes by ending the app (AppExit after the Rematch or menu picks), so in-match culling after it is not
  reached in the same world. The hold is still released if the ceremony resource goes.

## Checks

- `tools/check.sh -p hst-base cull`: 3 tests pass. `tools/check.sh -p hst-play ceremony`: 10 pass.
- Shots on court 1 (the user's school court), `HST_STATS=4`, `HST_WEATHER=0`, `--no-hud`. Frames every 2 s along the
  orbit with `--cull` on and `--cull off` match by eye: building, trees, net and umpire are present in all of them
  (`context/b864/run4/grid.png`). 0.1 s sequences of 150 frames with the old build and the fixed one are in
  `context/b864/run6/`.
- Log runs: with `HST_STATS=4`, "culling held off" appears right after "winners' ceremony" and holds through "result
  screen opens". With `HST_INTRO=1`, the intro's hold is on and "culling back as set" comes about 4.5 s later, as before.

## Not verified / not 1:1

- The single-frame pops were not caught in our own shots of the old build. 0.1 s screenshots are about 6 frames apart
  and miss one-frame vanishes. The fix rests on the mechanism (the passes that `Off` turns off are the eye-dependent
  ones) plus the on/off shot match.
- Only court 1, one window size, no texture packs or mod courts shot.
- Presentation only: it touches no sim RNG or match timing, so no oracle proof is needed (PLAN in-match presentation
  rule).
