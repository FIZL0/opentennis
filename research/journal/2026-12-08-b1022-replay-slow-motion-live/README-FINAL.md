# B1022: instant replays flashed past their slow motion in the real game

## Task

User live test, 2026-12-08: replays seemed to start late in the rally, cut between cameras too quickly, and lack the original's camera angles and slow motion. Compare side by side with the original (PCSX2 slot 5, forced replays) and match by eye.

## The original (PCSX2, slot 5, replay forced after the first point)

- Scripts: `context/b1022/save.py` forces the replay and saves scratch slot 8 at that moment. `context/b1022/look.py` loads slot 8, logs tick, phase and replay camera per vsync, and takes screenshots. The copy was run at 5% speed (HST_SPEED=0.05), so the hotkey screenshots land within a vsync of the logged one. At full speed they lag 40+ vsyncs.
- Logs and shots: `context/b1022/run1/slow.txt` with `context/b1022/run1/shots/` (the skip), and `context/b1022/run2/slow.txt` with `context/b1022/run2/shots/` (through the post-point). Sheets: `context/b1022/run1/sheet_skip.png`, `context/b1022/run2/sheet_orig.png`, `context/b1022/run2/sheet_orig53.png`.
- This settles an open point from B996 and B997. The original's skip from the serve to the highlighted shot is not drawn. The screen holds the last live frame (the post-point, with the "Smash Ace" text) frozen for about 44 vsyncs (0.73 s) while ticks 0 to 854 run. Then it cuts straight to the winning shot's close-up (camera 0x45 at tick 855). So the original also starts late in the rally, right at the winning swing. That part of the report is the original's behaviour.
- After that come: the close-up, slowed (about 85 vsyncs; across the nine replays in `context/b996/run1`, 80 to 117); radial speed lines at the end of the smash close-up; the still shot 0x53 (about 99 vsyncs, no speed lines by its third vsync, with the "84 mph" serve and smash speed readout on screen); the post-point; the cut-away.

## Ours before (the bug)

- Live capture: `context/b1022/drive.sh` runs our release build (all CPU, stage 1, HST_REPLAY_EVERY=1) and takes a screenshot every 0.2 s from the first replay. Before the fix: `context/b1022/ours1/` (run.log, frames f000 to f035, sheet `context/b1022/sheet_ours1.png`).
- In the log, the close-up lasted 0.17 s (camera 0x38 at 43.337 s, the still shot 0x53 at 43.510 s). In replay 2 it went 0x33 to 0x5a in 0.17 s, and replay 3 had no close-up at all. In the frames, the close-up sits on one 0.2 s frame only.
- The B996 frame-loop test gave the same close-up as 111 slowed frames. So the slow motion was lost only in the real app.
- Cause, found with a temporary per-tick log in the pacing (`context/b1022/dbg1/run.log`): the frame that runs the skip's hundreds of ticks takes most of a second of real time live. The next frame's clock sees that long frame. Capped at 250 ms, it runs about 15 ticks at once at full speed. The slowed ticks are included: the speed changes per tick, but that frame's time had already been banked at full speed. So the first 15 or so ticks of the replay, which hold the whole slow-motion lead-in to the winning shot and the start of the close-up, went by in one frame. That is why it looked like it started late, cut too fast and had no slow motion or close-up angles.
- The frame-loop tests never saw this, because every frame there is exactly 1/60 s.

## Fix

- `crates/hst-play/src/play/replay_pace.rs` (`pace`): on the skip's last tick, the next frame's clock is capped at one tick. So the frame after the skip shows the replay's first tick, and the slow motion runs from there.
- Test `crates/hst-play/src/play/replay_camera/feel.rs`: `a_long_skip_frame_still_slows_the_close_up`. It is the B996 check, with the frame after each skip lasting 600 ms, as it does live. On the old code it reports "close-ups at full speed: 0 of 12 slowed". With the fix it passes.
- `tools/check.sh -p hst-play replay`: 45 tests pass.

## After

- Live, same capture: `context/b1022/ours2/` (sheet `context/b1022/sheet_ours2.png`). Close-ups now last 1.79 s, 1.87 s and 1.41 s on the first three replays (the original's were 1.4 to 1.95 s). Replay 3 now has its close-up (0x45).
- The picture holds the last live frame during the skip (about 0.3 s here), then shows the slowed close-up, the still shot, the post-point and the cut-away. That is the same order as the original.

Reproduced: yes.

## Sim RNG / timing

Clock only. The replay runs the same ticks. Nothing in the match or its generators changes.

## Not verified / not 1:1

- The freeze during the skip lasts as long as our skip takes to compute (about 0.3 s on this machine), not the original's ~0.73 s. It is not padded.
- The hit effect under a slowed close-up of a stroke shows as a large white-blue burst for about 0.6 to 0.8 s in ours (`context/b1022/ours2_lines.png`). The original's speed-lines frame seen here was on a smash: thinner lines over a visible picture. These are different shot kinds, so they were not compared like for like. Nothing changed there.
- Only one original replay (a smash ace, slot 5's first point) was captured frame by frame here. Timings for the others come from B996's log (`context/b996/run1`).
- Replays asked for with □ or △ get the same fix (same skip path) but were not captured live.
- The "84 mph" readout in the original's still shot: ours shows the same readout for serves and smashes. Our captured replay was a stroke, so the readout was not seen in ours.
