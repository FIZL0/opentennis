# B1035: instant replay starts too soon after the point

Reproduced: yes.

## Cause

Our game's own instant replay (the one the game plays on its own after a point, not one the player asks for) started
as the board's 30-tick pause ran out. The original waits about 7-8 frames (0.13 s) longer.

Our test `the_own_replay_starts_as_long_after_the_point_as_the_original` in
`crates/hst-play/src/play/instant_replay/delay_tests.rs` runs a bot match with the game's own replay forced at every
point. Before the fix it printed 30 ticks from the point's end to the replay, for all 12 replays (points, games and a
set alike).

Original, measured on PCSX2 slot 5 (bot match) with `research/b1029_replay_probe.py` in `end` mode, which forces the
replay 3 ticks into the post-point. Output `context/b1029/orig_end.txt` (git-ignored). Six replays:

- A plain point: the post-point runs 32 ticks, then the picture holds about 5-6 vsyncs on the last tick, then the
  replay's first picture. That is 37-38 vsyncs after the point's end (replays 1, 2, 3, 6: 37, 37, 38, 38).
- One point took 71 ticks (83 vsyncs). Likely a point with the judge's call sprite or a game; not identified.
- One point took 22 ticks, then 20 vsyncs the probe didn't sample (42 vsyncs in all).
- An older capture, `context/b996/run1` (forced as the board's pause runs out), gives the same 37-38.

## Fix

File: `crates/hst-play/src/play/instant_replay.rs`.

The game's own replay now becomes pending `OWN_DELAY = 7` ticks after the pause's end, so its first picture is the
38th frame after the point. Asked replays (□/△) are unchanged.

The test now asserts every non-match-ending replay comes at least 37 ticks after the point, and most at exactly 37.
After the fix it reads `[37, 37, 37, 37, 37, 37]`. All 51 hst-play replay tests pass.

Presentation only: the replay restores the serve's state and the live match resumes where the replay found it, so no
sim RNG or match timing changes.

## Spec review

- Fixed: the start check was an exact tick match (`==`), so a post-point cut short could skip the replay. It is now
  "at or past the delay", once.
- Kept: the match-ending point's exception (explained above) and the probe script `research/b1029_replay_probe.py`,
  shared with B1029, which captured the same runs.
- Replays asked for with □/△ still start on the press, as the original's do (the brief's slot-4 capture was one of
  those).

## Not verified / not 1:1

- The original freezes its last picture for about 5 vsyncs before the replay. Ours keeps playing the post-point for
  those ticks instead of freezing. The delay matches, but the content of those 0.1 s differs.
- The match-ending point's replay still starts as the pause runs out. Our port has no match-over phase, and its
  post-point can end with the umpire's match call before the delay is up (in the headless tests the call is silent
  and ends at once). The original's match-point delay was not measured.
- The longer delays on some points (71 ticks) were not tied to a cause. Ours follows the same board logic (a call
  sprite comes before the pause), but this was not checked point by point.
