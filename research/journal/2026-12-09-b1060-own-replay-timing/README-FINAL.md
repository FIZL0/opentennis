# B1060 — own instant replay: post-point timing, singles, cut-away screenshots

Follow-up of B1051. Its spec is `research/journal/2026-12-09-b1051-own-replay-reactions/SPEC.md`.

## Result

Reproduced: no. Nothing in the own replay's timing differs from the original. The own-replay singles behaviour
matches too. One unrelated singles gap was found and filed as B1061.

## What was checked

1. The cut-away screenshot at reaction frame 5, side by side with the original (run on PCSX2 slot 4, own replay
   forced).
2. Post-point timing: the spec says reaction 31 frames after the point ends, and 154 frames to the next serve.
3. Singles, with the same checks.

## Timing

- New probe: `context/b1060/probe.py`. It is B1051's probe plus the game's own tick counter on each row.
- Captures: `context/b1060/run1/plain-noshot.txt` and `context/b1060/run1/force-noshot.txt` (doubles, slot 4).
- The spec's 31 and 154 were vsync counts, not game ticks. The original lags a few vsyncs. The tick before the
  reaction holds for about 4 vsyncs while the cut-away loads. The same happens again before the serve.
- In game ticks: the post-point runs ticks 1 to 149, then the serve set-up. Reaction frame 1 falls on tick 33.
  Reaction frame 5 falls on tick 37.
- The replay's own post-point matches: ticks 1 to 149, reaction frame 1 on tick 33.
- This agrees with B48's 149-tick post-point.
- Ours: the reaction starts (the voice's frame 1) 32 ticks after the post-point's first tick, so on tick 33. The
  serve comes after 149 ticks. This is the same live and in the replay, in singles and doubles.
- The live post-point before an own replay: the original runs 32 ticks, then holds on the last tick for about 6
  vsyncs (38 vsyncs in all). Ours runs 37 ticks. That is B1035's deliberate 7-tick delay, a presentation choice.
  It is unchanged here.
- Longer points (reaction at tick 40, serve at 153 or 157, and game points where the board's turns are longer)
  come out the same in our plain and replayed runs. They were not compared to the original point by point.

## Singles

Slot 4 is doubles. No singles save state exists among the user's slots. So singles was compared against the
`bots_singles` recording's save state instead of slot 4.

Original singles came from the `bots_singles` recording's save state, copied to scratch slot 8. The match is Carol
against Lola, with bots. Captures: `context/b1060/singles/plain-noshot.txt` and
`context/b1060/singles/force-noshot.txt`.

- Own replay forced. The live post-point makes no reaction and no random draws. At the replay's reaction start the
  original makes 0 draws. Its plain motions are 45 and 44. It makes one voice draw, at frame 5. The post-point runs
  149 ticks. Reaction frame 1 falls on tick 33. Ours matches all of this.
- Plain singles point (no replay). The original draws 2 values at reaction start and plays team motions 50 and 51.
  So team picks happen in singles too. It makes no voice draw at frame 5. Ours makes no team pick in singles: 0
  draws, plain motions 44 and 45. This is outside this task's file (`react` in `play.rs`). Filed as B1061.

## Tests

File: `crates/hst-play/src/play/instant_replay/own_reactions_tests.rs`, commit b3f96890.

- `own_replay_post_point_runs_as_long_as_the_original`: singles and doubles. The own replay is forced at each point,
  and compared with a run with no replays. Each replayed post-point's reaction tick and serve tick must equal the
  same point's tick without replays. The first points fall on 32 and 149, which is the original's 33 and 149 in its
  numbering. The test pairs each replayed post-point with the same point of the no-replay run by the point's
  number. Live post-points are counted too. It asserts at least two replayed post-points at 32 and 149 ticks
  (spec review fix).
- `singles_own_replay_reactions_run_once_in_the_replay`: B1051's checks, run in singles.

Both pass. With the existing B1051 and B1058 tests, the file's filter runs 6 tests.

## Screenshots

Side by side, with labels above each picture: `context/b1060/side_by_side.jpg`.

- Original, own replay's post-point cut-away: `context/b1060/run2/force-snap.png`. It was taken with the pad
  screenshot hotkey at reaction frame 3, and landed a few frames later.
- The original's cut-away holds still from reaction frame 2 to the end of the post-point. B1051's `force.txt` has no
  camera change from frame 2 until the serve. So the shot, landing a few frames after frame 3, shows the frame-5 view.
- Original, live cut-away for the same point, no replay: `context/b1060/run2/plain-snap.png`.
- Ours: `context/b1060/ours2/s19.75.png` and `context/b1060/ours2/s20.00.png`. This was an all-CPU doubles match
  with `HST_REPLAY_EVERY=1`, on our first point's own replay. They were picked by wall-clock second
  (`s19.75`, `s20.00`). Their exact reaction frame is unknown.
- Tooling note: `tools/screenshot.sh` took 5 to 7 seconds on this copy. F8 sent through hyprctl did not reach the
  copy, so it fell back to the pad hotkey after a 3 second wait. The first try therefore landed on the next point.
  Sending L3 and R3 straight from the probe landed within a few frames.

By eye, both are behind-the-player shots at about waist height. The player is centred, with the net and the partner
in view, and the shot dissolves in. The original's own-replay shot is a different angle from its live one, as the
spec says. Ours fits that kind of shot.

## Not verified, not 1:1

- Not the same rally. The original's slot 4 rally cannot be replayed in our sim. So the screenshots compare the kind
  of shot, not the same moment of the same point.
- Our screenshots draw no court or stadium. This is the runner slot's environment, and B996 saw the same. So the
  backgrounds cannot be compared.
- Our cut-away shows the scoreboard, and a finish banner over it, in that point. That point was a service ace. The
  original's frame had neither. Its point had no banner, and board timing is in spec R1. This is presentation, and
  it is not being chased.
- The original's cut-away holds still for the whole post-point in this rally. Ours can orbit. B1051 already noted
  this.
- Timing was compared on the first points of one doubles match and one singles match only. Longer game-point timings
  were not compared with the original.
- The singles plain-point team pick and the frame-5 voice draw differ from the original. Tracked in B1061.
- Our screenshots' reaction frame is not known. They were taken by wall-clock time, not by frame.
- The vsync-to-tick reading of the spec's 31 and 154 rests on the new probe logs with the game's tick counter
  (`context/b1060/run1/*-noshot.txt`). It does not rest on a test.
- The live lead-in before an own replay stays as B1035 chose it. The original runs 32 ticks, then holds about 6
  vsyncs (38 vsyncs in all). Ours runs 37 ticks.
