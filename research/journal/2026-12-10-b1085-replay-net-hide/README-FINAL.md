# B1085: instant replay shots close to the net hide the player

Task B1085: instant replay close-ups and closing shots near the net drew the net right in front of the lens,
hiding the player. Seen in bug report bug-report-20261210-153355 (iOS), at the end of a game, with closing
shots 0x33 and 0x5a.

## Cause

`net_hide`'s `hide` passed `cutaway = Director.showing()`. That is false during an instant replay, so a replay
shot got the match camera's rule (net hidden only within 0.8 m, and only when its top is above the view's lower
line) instead of B654's cut-away rule (within 2 m, always hidden).

The same applied to B887's structures, billboards, umpire and spectators: `hide_around_eye` used
`Director.on_screen()`, and `figure_boxes` only ran during cut-aways.

## Repro

Headless bot match: characters 6 and 1, court 0, the replay-camera feel harness, the game's replay forced after
each point. It logged replay close-up 0x26 at replay tick 935, eye [0.0523, -0.2833, 1.5887], forward
[-0.3115, -0.1587, 0.9369], fov 40.35 degrees. The match rule (what main used during a replay) draws the net;
the cut-away rule hides it.

The court-1 headless run (characters 6 and 1, court set before start-up) logged closing shot 0x5a at replay tick
385 (match frame 13494), eye [-2.905, -0.61, 1.586], forward [0.254, 0.156, -0.955], fov 56.7 degrees. The match
rule draws it; the cut-away rule hides it. The same run also logged closing shot 0x5b (characters 3, 6).

## What changed

- `crates/hst-play/src/play/net_hide.rs`: `close_lens(cutaway, replay)` applies the cut-away rules while a
  cut-away or a replay camera shot is on screen. It is used in `hide`, `hide_around_eye` and `figure_boxes`.
  The match camera keeps the original's rule.
- `crates/hst-play/src/play/replay_camera.rs`: new `ReplayCamera::shot_on`, which reports whether a replay shot
  is on screen.

## Tests

- `net_hide::tests::a_replay_shot_by_the_net_hides_it`: checks both logged views (the 0x26 close-up and the 0x5a
  closing shot). Each is drawn under the match rule and hidden with the replay on. Cut-away-only boxes are tested
  with the replay on.
- `tools/check.sh -p hst-play net_hide`: 9 passed.
- Replay camera tests (29): pass.
- Spec review asked for the 0x5a view in the test and for two stale doc comments in `net_hide.rs` to be fixed
  (figures' boxes now also step in replay shots). Both are fixed.

## Not verified / not 1:1

- No `--shot` before/after of a replay closing shot by the net. Release-binary clips (HST_CLIP,
  HST_REPLAY_EVERY=1, all-CPU singles on court 1; characters 6, 1 for 6000 frames and 3, 6 for 3200 frames;
  before = main, after = the branch) had no replay shot near the net. The app's matches play out differently
  from the headless harness. After aligning the clips for load-time skew, the frames match.
- Court 0 draws no court in `--shot` runs, so the headless view can't be shot there.
- No test drives the systems themselves (`hide`, `hide_around_eye`, `figure_boxes` reading
  `ReplayCamera::shot_on`). The unit test covers the rule they share (`close_lens`). `shot_on` is true from the
  tick a replay shot starts. The replay step applies its view in that same fixed tick, before net_hide's systems
  run.
- Clips: `context/b1085/` (scratch, git-ignored).
- Hiding the net and players during replays is our addition (B654's rule extended to replays). It is not the
  original's behaviour.
