# B1137 — replay view through a hall's end wall (gag_c02_indoor)

Bug report 20261211-151055 (iOS, build b081c50, singles on the gag_c02_indoor court mod). B1135 hunted tracking shots 0x15 and 0x8 and couldn't find the wall. The report's log has the clue: two iOS screenshot notifications (UIApplicationUserDidTakeScreenshotNotification) during instant replay 1, which ran 0x6 → 0x1d → 0x6, with "culling held off" logged 11 ms in. 0x6 stayed on from 1.6 s to the end of that 1033-tick replay. So the frame the report means is the default tracking shot 0x6, not 0x15 or 0x8. No need to ask the user.

## Cause
- Tracking shot 0x6 stands at the match camera's own eye, (0, −11.9, −39.2) in game space, behind the hall's end wall at z −24.8.
- That wall is a `__clear` piece: the match hides it while it stands between the eye and the court.
- B995 (user 2026-12-08: no culling and no anti-blocking during replays) holds cull::Off for the whole replay, and clear_view drew every `__clear` piece under cull::Off. So the replay's 0x6 showed nothing but the wall.
- The replay sight check (sight.rs) let it through because match-camera eyes are exempt ("the court is drawn for those"). That is true in the match, not under the replay's hold.
- A temporary log showed: 0x6 eye = first match eye, match-eye-near true, wall blocks the line to the ball.

## Reproduced
- Before (main at f8cb2b24): pinned-seed all-CPU singles on gag_c02_indoor (HST_WEATHER_SEED=1234 HST_REPLAY_EVERY=1 HST_CLIP=700, --stage 4 --court 4 --singles --chars 8,1 --umpire 3 --pads -,- --court-mod …/gag_c02_indoor --shot).
- On this seed the first 0x6 stints end before the replay's cull hold starts. A temporary hack (not committed) held culling off for the whole match: the match camera and the replay's 0x6 both show only the wall (context/b1137/hack/s.png).
- Without the hack, normal runs: context/b1137/before, context/b1137/before2.

## Why not a sight.rs-only fix
- Making 0x6 give way would cascade to the match-camera fallback, which stands at the same eye, so the wall would still show.

## Fix
- crates/hst-base/src/court_mod.rs: new resource ClearsInReplay. clear_view keeps hiding a `__clear` piece that stands between the eye and the court while it is present, even under cull::Off. The intro flyover (B583) still draws them all.
- crates/hst-play/src/play/replay_camera/sight.rs: new system `clears` inserts the resource while g.instant.replaying and removes it after. Registered in the replay_camera.rs plugin.
- Any non-match replay eye behind a clear piece is already blind (opaque() counts `__clear` triangles as solid), so in practice only the match camera's own view sees through, as in the match.
- This bends B995's "nothing hidden during replays" for court-mod clear pieces only. They are a court-mod feature the disc courts don't have.

## Test
- court_mod test a_replay_keeps_a_clear_wall_out_of_sight: match hidden; Off + ClearsInReplay hidden; Off alone (intro) drawn.
- It fails with main's rule (panics at "a replay") and passes with the fix.
- tools/check.sh -p hst-base court_mod: 23 pass. tools/check.sh -p hst-play replay_camera: 32 pass.

## After
- Same hack build plus the fix: 0x6 during the replay and the match camera show the court like the match (context/b1137/after-hack/s.png). Side by side: context/b1137/pair/before-after.png.

## Not verified / not 1:1
- The report's own recording can't be replayed (B1136), so its exact frame was inferred from the log's screenshot timing, not seen.
- The after capture used the hack that holds culling off all match. The mechanism is the same as the replay's hold, but a plain run where 0x6 runs under the hold wasn't captured on this seed.
- M129's GS_CLEAR (big blockers right in front of the lens) still stands down during replays. Not needed on this court.
- Only gag_c02_indoor checked.
- Presentation only, no PINE comparison (PLAN: in-match presentation by eye).

## State
- Reproduced: yes.
