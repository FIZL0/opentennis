# B1159a: replays drew their skip

## The report

Player report 2026-12-14 (3 times in 2 games): replays sometimes run very fast on screen, and most open with the players twitching for about a second.

## Cause

B1101 spread a replay's unseen ticks (the skip up to its first drawn tick, and a ✕/○ skip) over several frames with a 12 ms budget per frame, and chose to draw those frames as a fast-forward (the original shows one). Every replay drew it: on this desktop 16–87 frames (0.3–1.5 s) of players moving at many times speed. That is the twitch and the fast stretch. B1101's checks measured frame stalls, not what those frames drew, so nothing caught it; it was a deliberate choice there, now reversed at the player's request.

## Reproduced on main (before)

1. Test `replay_pace::unseen::tests::replays_never_draw_their_unseen_ticks` (□ replay of the first point, ○ in its rally, catch-up budget spent every frame) on main's behaviour (log only, no hide): FAILED, "221 replay frames, 63 ran unseen ticks, 63 of them drawn". Output: context/b1159a/before/test.txt.
2. Live: release build, `--play --pads -,-,-,- --replays on --sets 1 --games 3`, HST_REPLAY_EVERY=1, HST_WEATHER_SEED=1234, real clock, hidden shot window, 300 s. New per-replay log line "replay pace N: ... frames of unseen ticks, K of them drawn". All 13 replays drew their skip: 19, 16, 53, 71, 87, 45, 50, 23, 34, 69, 64, 29, 48 frames, every one drawn. Log: context/b1159a/before2/log.txt.

## Fix

New module crates/hst-play/src/play/replay_pace/unseen.rs: while a frame runs unseen ticks (a planned replay before its first drawn tick, or a catch-up still owed), every 3D camera drawing the scene is turned off before the frame renders, and turned back on once they are done. The scene image keeps the last frame drawn, so the screen holds still; the first frame shown is the replay's own first drawn tick. Same ticks, same order: the match is unchanged. Each replay also logs its pacing (start kind, shots, first drawn tick, slow-motion kind) and how many frames held the picture and how many drew unseen ticks.

## After

- Same test passes: no frame drew unseen ticks; the first frame back is the replay's first drawn tick, camera on.
- Same live run: 13 replays, 16–72 held frames each, 0 drawn (context/b1159a/after2/log.txt).
- Screenshots from a run with a temporary screenshot hook (context/b1159a/after/): the held frames show one still picture (the serve set-up the replay started from, with the "Replay" banner), and the first shown frame is the replay's opening close-up.
- All 92 hst-play replay tests pass.

## Not verified / not 1:1

- The original shows a fast-forward here; we now hold a still picture instead (player request), so this is not 1:1.
- The hold lasts as long as the catch-up: up to ~1.2 s on this desktop, longer on a slow phone. Not measured on a phone (none reachable unattended).
- Not checked on split screen (two scene cameras: both turned off the same way) or on iOS/Android by eye.
- B1159's other points (whole rally replayed, serve/ace slow motion vs the original) are not part of this task.
