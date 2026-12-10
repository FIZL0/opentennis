# B1101: replays freeze when skipped or started

## The task

Replays froze for 90-720 ms on a busy desktop when the skip button (✕/○) was pressed or a replay started. The skipped ticks and the replay's unseen run-up all ran in one frame of the fixed-tick loop. Spread them over a few frames or hide them.

## Reproduced (before)

Two ways:

1. New test `replay_pace/catch_up_tests.rs` (`a_spent_budget_spreads_the_catch_up`) on main's code: an asked replay with ○ pressed in its rally ran 278 ticks in one frame.
2. Live: release build, bot match (`--play --pads -,-,-,- --replays on --sets 1 --games 3`, `HST_REPLAY_EVERY=1`, `HST_FPS=1`, hidden shot window, load average ~11-17). The catch-up budget was set to unlimited, which equals the old one-frame behaviour. Every replay start froze: 170, 146, 424, 536, 610, 407, 417 and 218 ms (replays of 290-1098 ticks). The log's "match ticks … most N ms" matched each freeze. Logs: `context/b1101/before/log.txt`.

## What changed

- `crates/hst-play/src/play/replay_pace.rs`: a **catch-up** (`replay_pace::CatchUp`) is the ticks the clock is ahead during a replay, from its run-up or a ✕/○ skip. A frame spends at most 12 ms of real time running them, and at least 8 ticks, so a slow phone still finishes a 300-tick run-up in about 40 frames. The rest carry to the next frames.
  - Same ticks, same order. Only the clock changes, so the match is identical. The test checks the score after the replay matches the one-frame run.
  - The in-between frames show the fast-forward. The original's replays show it too (B1029b's journal).
  - A replay starting or starting over drops what an earlier skip still had to catch up.
  - A slowed tick does not drop carried catch-up ticks as if they were one long frame.
  - On a manual clock (tests, recorded clips with `HST_CLIP`) the budget is off unless set, so frame-loop tests and clips stay deterministic.
- `instant_replay.rs`: only a comment now points at the catch-up.
- Test: the new test sets the budget to zero (every frame at most 8 ticks) and to unlimited (278 in one frame), and compares the match.

## After

Same live run with the 12 ms budget (`context/b1101/run2/log.txt`, load ~20):

- 7 replays (290-1098 ticks).
- "match ticks most" 12.5-13.2 ms at each replay.
- Slowest frames during replays 14-20 ms, plus one 40 ms frame at the first replay.

The test passes (at most 8 ticks a frame, same score). All 86 hst-play replay tests pass.

## Not verified / not 1:1

- Not run on a phone (none reachable unattended), so phone stall times are not measured.
- The fast-forward frames now visible at a replay's start (a few frames on a desktop, more on a slow device) were not compared side by side with the original's fast-forward. Presentation only has to feel right.
- Not checked by eye with a screenshot.
- The budget values (12 ms, 8 ticks) are our choice, not from the original.
