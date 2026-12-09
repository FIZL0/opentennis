# B1027 Change-ends camera with the follow (alternate) camera

## Reproduced

- A plain bot match with the alternate camera on glided fine through the change of ends (unit test and a desktop
  run with an idle keyed human, per-frame camera log): the bug needs an instant replay of the game's last point.
- Desktop, `hst --play --singles --pads -,k,-,-`, `camera.txt` = close, `HST_REPLAY_EVERY=1`, a temporary per-frame
  log of the shown eye (not committed): after the replayed game point the change of ends showed the **normal**
  camera's move (no alternate view at all), then on the serve's first tick the picture jumped 18.8 m to the
  alternate camera's view. Logs and per-frame jump lists: `context/b1027/` (before: cam2, after: cam3).
- The bug report's own log has no change of ends in it, but it shows replays playing after points on the phone, the
  same path.

## Cause

The replay flag stays up after the replayed rally, through its post-point and the change of ends, until the next
serve's set-up clears it. The alternate camera treated the whole stretch as "a replay is on screen" and handed the
picture to the shared camera; the change-ends move was the shared camera's, and the alternate camera cut back in at
the serve.

## Fix

`alt_camera.rs`: during the change of ends a replay doesn't count as on screen (the move overwrites the replay
camera's shot there anyway), so the alternate camera's own glide behind the new end runs as without a replay.
Test `the_alternate_camera_glides_through_the_change_of_ends` (plain, and with the replay flag up through the post-point
and the change of ends) failed before the fix (`ChangeEnds(79): starts at [0, -11.9, -39.2] where ChangeEnds(80) ended at [5.7, -0.06,
-19.8]`) and passes after. The desktop re-run: alternate camera shown on every change-ends tick, no frame-to-frame
eye step over 0.15 m, no jump at the serve.

## Other camera choices

- Normal camera: glides with or without a replay (it was the fallback the bug showed).
- Own camera (online / local multi, B486): its change-ends glide is a function of the phase only, no replay check.
- Challenge fixed camera: the shared camera's move.
- Split view: doesn't gate on the replay flag. None of these need a change.

## Not verified / not 1:1

- Not tried on the iPhone build itself (desktop reproduction only); the phone runs the same code path.
- By eye: 24 screenshots 0.25 s apart through the replayed point's change of ends after the fix
  (`context/b1027/after-montage.png`) show the close camera moving from low behind the player up to its view behind
  the human, and the serve carrying on from that view. No video; the frame-by-frame check is the camera log. The first
  change-ends tick still cuts from the post-point view to the start of the move, as the normal camera does (by
  design, B49).
- The other camera choices were checked by reading their code, not by a capture each (they don't read the replay flag
  for the change of ends).
