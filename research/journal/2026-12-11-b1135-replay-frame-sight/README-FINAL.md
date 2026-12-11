# B1135 — replay shots on court mods that frame no play

Bug report 20261211-151055 (iOS, build b081c50, singles on the gag_c02_indoor court mod): instant replay shots showed a wall, or neither player, and the log had no "can't see the play" line. The user used Change Camera, so tracking shots 0x15 and 0x8 were in play.

## Reproduced
- The report's own recording (HST_REPLAY=<zip>#0 --match 1) never reaches a serve on this build (2739 frames, no point), so it couldn't be replayed. Filed as B1136.
- Instead: pinned-seed all-CPU singles on gag_c02_indoor (HST_WEATHER_SEED=1234 HST_REPLAY_EVERY=1 HST_CLIP=2400 HST_SIZE=480x270, --stage 4 --court 4 --chars 8,1 --umpire 3 --pads -,- --court-mod …/gag_c02_indoor --shot), with a temporary hook forcing the Change Camera count (removed before commit). Captures: context/b1135/before, before-c1 (0x15), before-c2 (0x8), before-c3, after-c0, after-c2.
- Before: tracking shot 0x8 (eye fixed near (−7.2, −4.0, −7.2), half-angle 0.305 rad, swinging) had 578 replay frames with neither the ball nor any player's chest inside its 4:3 picture, and the sight check passed every one: B1062's check only tested sight lines through the court's triangles, never whether the shot pointed at the play. Sheet context/b1135/before-c2/sheet.png shows the net and umpire chair with no players.

## Fix (crates/hst-play/src/play/replay_camera/sight.rs)
- New Blind::Frame and ReplaySight::blind_view(view, ball, feet): the old blind() checks first, then the shot is blind when the ball and every player's feet and chest are outside its picture: horizontal half-angle = the view's fov, height = that times the 4:3 aspect (hst_sim::camera::ASPECT), so a widescreen window only shows more. Disc courts and match-camera eyes are never checked, as before. show() uses blind_view, so the same rules apply: a fresh shot gives way at once, a running one after HIDDEN_FRAMES (8) in a row.
- Test: sight_tests.rs a_view_that_frames_no_play_is_blind (looking away, behind the lens, chest only in frame, just above the 4:3 frame, scenery first, disc court).

## After
- after-c2: every forced 0x8 gives way ("replay camera 0x8 can't see the play on this court (Frame, eye -7.2 -4.0 -7.2)", 5 times) and the next pick or the match camera shows the play.
- after-c0 (normal picks): no "can't see" lines; the frames match the before run apart from sub-pixel render noise, so normal picks and the match are unchanged.
- tools/check.sh -p hst-play sight: 10 tests pass.

## The wall: not found
- In game space the c02 hall's walls are at x = ±28.4 and z = ±24.8; the near end wall is a "__clear" node (hidden when it stands between the eye and the court), with an alpha-tested (MASK) window band above it and roof beams around y −8.
- Tracking shot 0x15 drifts from (−2.7, −3.3, −19.5) back to (4.5, −9.9, −26.4) over a long replay. Sweeps of eyes behind the wall against a grid of ball and player positions: past z −25 the eyes above about 3 m are already blocked by opaque beams and wall, so they give way. The only eyes behind the wall that pass are low (about 1.5 m up) and look in through a blended glass pane near the floor; no recorded shot used such an eye.
- Counting MASK (alpha-tested) pieces as solid changed nothing on this court, so they stay see-through: elsewhere they are chain-link fences and cut-out foliage you can see through, and counting them would turn down good shots.
- Follow-up B1137: get the frame the report means from the user and find the shot.

## Not verified / not 1:1
- The report's own recording couldn't be replayed (B1136); the fix was shown on pinned-seed clips only.
- The wall symptom is not reproduced or fixed (B1137).
- The 4:3 frame is conservative on a widescreen window (a player only at the far side edge counts as out of frame).
- Whether the original's 0x8 tracking shot swings off the play on disc courts too was not checked; presentation only, no PINE comparison (PLAN: in-match presentation matches by eye).
- Only gag_c02_indoor was checked; other court mods weren't swept for more turned-down picks.
