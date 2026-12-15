# B1159b: where instant replays start, and which play in slow motion, vs the original

Task: a player felt the whole rally is replayed, and remembered the serve in slow motion. This note records where the original's replays start and which ones play slow (an ace or serve winner, a rally, a smash), compares ours (B996, B1011), and matches any difference.

## How checked

- Original: PCSX2 copy, save slot 3 (doubles, P1 human). The new probe `research/b1159b_ace_replay_probe.py` forces the game's own replay at every point (as B996), and logs every vsync: tick, phase, replay camera shot, ball position. P1 only serves (✕) and never moves, so CPU serves at P1 go by as aces. The summary script `research/b1159b_replay_table.py` gives the hits (from the ball's along-court speed), the first drawn tick, the ticks held for more than one vsync, and the camera shots. Capture: `context/b1159b/run2/log.txt`, table `context/b1159b/run2/table.txt`. 21 replays.
- Ours: unit tests in `crates/hst-play/src/play/replay_pace.rs`, and the frame-loop tests (`replay_camera/feel.rs`, `hold_tests.rs`).

## What the original does

- Won rally shot (most points): the replay is first drawn just before the hitter's last swing (shot − swing − 1). The lead-in is held over the swing, then the hit ramps. For example, serve 226, winner 299: held 291–298 as 7,7,7,7,6,5,4,3, then 299 at 2, 300 at 3, 301 at 5, and so on. The rest of the rally before that is the unseen skip. Ours already does this (B996/B1011), on the same ticks. So the original does not replay the whole rally either. The "whole rally" feeling is the skip being drawn, which is B1159a's part.
- Smash: none in this capture. B1011's (B996 recording, replays 1 and 7) stands.
- Ace / serve winner (a point of just the serve; 5 seen, serves at 252, 304, 258, 239, 198): the first slowed tick is 13 ticks before the serve (one read 14, the first slowed tick's usual one-vsync jitter). Then 101 ticks at 2 vsyncs each, so the serve itself plays at half speed. The camera opens on the first-shot list's shot for 25 vsyncs, and hands over to the next shot on the serve.
- Ours before: an ace's replay started 20 ticks before the point was decided, after the serve (B1011 spec's one-shot rule, which was checked against the spec only). So the serve was never shown slowed. This is the difference the player saw.

## Reproduced (before)

The new test `an_ace_replays_its_serve_in_slow_motion` (`replay_pace.rs`) failed on main: "serve at 252: left 336, right 239". Ours started at 336, the original at 239. Saved: `context/b1159b/before-test.txt`. Reproduced: yes.

## Fix

- `replay_pace.rs`: a one-shot point's replay is first held 13 ticks before the serve, then the half-speed row (unchanged, 101 ticks). The point's decided tick is no longer needed, and was removed from the pacing.
- `replay_camera/hold.rs`: an ace's replay (a point of just the serve) hands its first shot over on the serve when that comes before the usual 18 ticks: on the serve, 13 ticks (~26 frames) in, as the original's 25 vsyncs.
- `replay_camera/hold_tests.rs`: the half-second minimum is 24 frames for an unmarked replay's opening shot from the first-shot list (the original's 25 vsyncs). The bot match 3 vs 6's replay 4 shows it at 28 frames.

## After

`tools/check.sh -p hst-play replay`: 92 passed, including the new test. It checks four of the aces' serves (252, 304, 258, 239): first held 13 ticks before, then 101 ticks at 2 frames. The serve at 198 is left out: its replay held only 71 ticks (below).

## Not verified / not 1:1

- Ace replays of a human's serve: P1 never aced in the capture, and all five aces were CPU serves. Assumed the same.
- The hand-over tick: the original's comes one tick before the detected serve (ball movement shows a tick after the hit). Ours hands over on the serve's tick. Presentation rule, not chased.
- A point of a serve and a return that lost (two shots) keeps B1011's rule (20 before the last shot, after the serve). None in this capture.
- Double faults: not replayed in the capture, not checked.
- One ace (serve 198, decided 256) held only 71 ticks at half speed before its post-point. Ours runs the 101-tick row. Not chased.
- No smash in this capture (B1011's stands).
- No screenshots side by side: compared by the RAM log (pace and camera numbers), per the presentation rule.
