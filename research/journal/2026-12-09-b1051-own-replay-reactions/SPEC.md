# B1051 — behaviour spec: post-point reactions when the game's own instant replay is coming

## Scope

What the players, the broadcast camera and the reaction voices do after a point ends, when the game has decided to
play its own instant replay for that point. Covers the live post-point (before the replay), the replay's own
post-point, and the hand-off back to live play for the next serve.

Measured on one rally: a doubles match, four human-or-CPU players, with the Replays setting on. Singles has not been
probed. The counts in rules 2, 3 and 5 come from that one rally.

Out of scope: the replay's own camera path, the instant replay's timing before it starts (B1035), and the voice
samples themselves (B1034 already ports the instant-replay voice keys).

## Terms

- **Own replay coming**: the game's own instant replay has been decided for this point (at the point's end, by the
  replay decision, and our Replays setting lets it start), and has not started yet. Waiting for the scoreboard pause
  to end and the replay delay counts as "coming". A □ on the tick the board's pause ends overrides it (R6); △ can
  also set it (R7).
- **Own-replay point**: from that replay decision until the next serve set-up that does not start a replay, including
  the replay itself and its post-point, whichever replay plays (R6).
- **Own replay**: the replay that the decision above starts. A replay asked for with the square or triangle button is
  not an own replay, except the case in R7, and nothing in this spec applies to it except where a rule says so (R6, R7).
- **Reaction**: the players' celebration or dejection after a point, with its motions, team pick and voices.
- **Reaction frame N**: N frames after the reaction started (frame 0 is the start).
- **Post-point**: the stretch after a point ends, before the next serve is set up.
- **Shared generator**: the one random generator that the match and the reactions draw from. "Draws" are the number
  of values taken from it. The generator is restarted at each serve set-up. A replay's start puts back the state the
  replayed point's serve set-up had, whatever started the replay (measured: the same count at the start of the forced
  replay and of the □ replay).

## Rules

R1. While the own replay is coming, the live post-point does nothing of its own. It does not send the players'
reaction to the point, and it does not move on toward the next serve. It only waits for the scoreboard pause to end;
the replay then starts after its delay. Nothing the reaction would set off happens live:
- no reaction motions (each player keeps what they were doing);
- no doubles team-reaction draw;
- no reaction voices and no draws for them;
- no post-point cut-away (the broadcast camera stays on, drifting as usual);
- no AI reaction-time steps;
- a press of a button does not turn off a reaction, since none is running.
Measured: in the forced run the shared generator made zero draws from the point's end to the replay's start, the
players' reaction state never started, and the camera stayed the broadcast one.

Other parts of the match also hold back live while the own replay is coming (presentation, read from the original's
logic; the first two were not reached in the measured rally):
- No finish banner live. A point won outright with no line call ("Service Ace", "Return Ace", "Smash Ace",
  "Counter") gets no banner and no banner sound in the live post-point. The point's end in the replay raises it as
  usual, because the own replay is no longer "coming" by then. So the banner shows once, in the replay.
- The scoreboard does not switch to its new-score display (a point, game, set or tiebreak point), nor to its
  change-of-ends display, while the own replay is coming. Clearing the board and showing a line call still go
  through. In practice the replay is committed one tick after the board's pause ends, and the new-score display
  would come about 23 ticks after that (measured on the plain run). So the live board never shows the new score
  before the replay. It shows it in the replay's post-point, 23 ticks after that pause ends, as on a plain point.
- Court 5's creature crowd does not stand up for the point's end at all. Without an own replay it stands up for a
  game, set or match won, or for any call other than a fault, let or net. Our port already does this (the crowd's
  cheer rule reads the replay decision), so nothing changes there.

R2. Outside an own-replay point (a normal point, or a replay asked for with square or triangle on such a point), the
reaction starts 31
frames after the point's end in this rally. The count is the same live and in a replay. In doubles, each player draws
once from the shared generator for the team-reaction pick at reaction start (4 draws in total). Without an own replay
there is also one draw at reaction frame 5 for the reaction voice.

R3. In the replay's post-point of an own-replay point, the reactions do start, 31 frames after the replayed point's end.
But the doubles team-reaction pick is skipped for every player:
- every player plays the plain winner or loser motion (the measured plain motions: team-pick ones 52, 50, 51 on the
  plain run; plain 45, 44, 45, 44 in the replay);
- no draw is made at reaction start, so the generator's count does not move there.
The reaction voice at reaction frame 5 still draws as usual (one draw) and uses the instant-replay voice keys from
B1034. The team-reaction skip holds for the whole own-replay point. Live there is no reaction at all (R1), so the skip
only shows in the replay.

R4. Camera at reaction frame 5. In a live point and in the replay's post-point alike, the post-point cut-away takes over
on reaction frame 2 and holds still through frame 5. The reaction voice's view test at frame 5 runs against the
camera the previous frame was drawn with, which is the cut-away camera, never the replay camera. In the replay the
cut-away shot differs from the live one: the eye is about (1.53, 0.86, 20.52) in the replay against (0.94, 0.86, 20.64)
live, and the framing looks slightly different. The players' motions differ too, so the framing need not match the
live one. Because the camera holds still from frame 2 to frame 5, the order of the voice step and the cut-away step
within frame 5 does not change the result, as long as the cut-away has taken over by frame 2.

The replay's cut-away is the only one for an own-replay point, since live has none (R1). Choosing a cut-away moves
the cut-away's own choice state on: the next shot taken from each list, and the side of the orbit, which flips on
every cut-away. That state moves once per own-replay point, in the replay, and the match keeps it afterwards (R5).
The port must not move it in the live post-point before the replay. The framing itself is presentation (PLAN.md: by
eye). The port checks it with screenshots of the replay's cut-away at reaction frame 5, side by side with PCSX2 slot
4 and the own replay forced. It does not have to match the live cut-away, nor the original's to the pixel.

R5. After the own replay, the match goes on from the replay's post-point. The replay runs its post-point to its own
end: measured 154 frames from its point's end to the next serve set-up. Compare the 38 frames of live post-point that
run before the replay starts. Then the next serve is set up. The players react once, in the replay; the live reaction
never happens, before or after. The shared generator is restarted at each serve set-up (the count goes back to a small
value in both runs), so the post-point's draws do not carry into the next point.

R6. Buttons while the own replay is coming. The game commits to the replay one tick after the scoreboard's pause runs
out. Measured: the board's pause ended on one tick and the replay was committed on the next. The replay's first
picture came 7 ticks after that, 38 ticks after the point's end. While the replay is coming:
- Before the board's pause has run out, □ does nothing. Asking for a replay needs the pause over, and the live
  post-point is idle.
- A □ that lands on the tick the board's pause runs out takes over. The replay that starts is then a □ replay: it
  starts from the serve, as a □ replay does, and it does not count as the game's own replay while it plays. But the
  point is still an own-replay point. In the replay's post-point the doubles team-reaction pick is still skipped
  (plain motions, no draw at reaction start), and the voice still draws once at reaction frame 5. The voice keys
  follow the same own-replay-point mark, so they are the instant-replay keys (read from the original's logic; the
  keys themselves were not logged in this run). The live post-point stays idle: the □ replay starts at the end of
  that tick.
- After that tick, □ changes nothing. A press landing one tick later left the game's own replay as it was.
So the own-replay point (Terms) lasts whatever replay finally plays. "Own replay coming" lasts through the 7-tick
delay after the commit, until the replay starts (measured), unless the □ above overrode it.

R7. △ in a replay's post-point (asking for the replay again) marks the replay it asks for as "coming" in the same
way. That replay then counts as the game's own replay while it plays, the one exception to the Terms rule that a
button-asked replay is not an own replay. It does not make the point an own-replay point if it
was not one already. Read from the original's logic, not measured, and outside this task: the port leaves △ as it is.

Ordering summary for one own-replay point:
1. Point ends; replay decision made. Live post-point: nothing runs (R1).
2. Scoreboard pause ends. On the next tick the replay is committed; on that pause-end tick a □ can turn it into a □
   replay that keeps the own-replay point's skips (R6). 7 ticks later the replay starts.
3. Replay's point plays. Its post-point starts; reactions start 31 frames after its end (R2 count), with plain
   motions and no team pick (R3).
4. Frame 2: cut-away takes over. Frame 5: reaction voice draws once and views the cut-away camera (R4).
5. Replay's post-point runs to its end (154 frames from the point's end), then the next serve is set up and the
   generator restarts (R5).

## What our port does today (the gap)

With the own replay coming, the live post-point still:
- flips its reaction moment (`reacted`);
- runs `react`: the motions, the doubles team-reaction draws from the shared generator, and the AI reaction steps;
- runs `reaction_voices::step`, which draws for the voice. B1034 only mutes the line, the draws still happen.

The replay's post-point makes the doubles team-reaction draw too, so R3 is not met.

The per-player view at frame 5 uses `LiveViews` (the live point's verdict kept for the replay). It does this because in
our replay the camera at frame 5 is still `replay_camera`'s, not the cut-away camera. R4 needs the test to run against
the cut-away camera, so `LiveViews` is not the intended answer.

`reaction_voices::step` and `cutaway::step` have no fixed order between them. R4 says the order does not matter once
the cut-away has taken over by frame 2, so the port needs the cut-away to take over by then.

`resume::put_back` (B1028) puts the live match back when the replay's pads run out, and the post-point then goes on
live with the replay flag still set. Once live no longer reacts (R1), that live continuation would react a second
time unless the replay's post-point state carries on as R5 says. Carrying that state across is part of the port, in
`instant_replay/resume.rs` as well as the task's own files.

The finish banner is raised in the live post-point and again in the replay. The original raises it only in the
replay (R1).

□ asks for a replay through all 7 ticks of the own replay's delay, and it clears the decision, so `own_replay` reads
"neither" afterwards. The replay that plays then makes the team-reaction draws and uses the plain voice keys. The
original takes □ only on the tick the board's pause runs out, and keeps the own-replay point's skips (R6). This is in
`instant_replay.rs` (`buttons`, `own_replay`), outside the task's listed files, like `resume.rs`.

## Evidence

Measured on PCSX2, save slot 4, a doubles match with four players. Probe script `context/b1051/probe.py` (scratch, not
in git). Two runs:
- `context/b1051/plain.txt`: no replay (the point is a normal one).
- `context/b1051/force.txt`: the game's own replay forced as the point ends, through the replay flags.

Key numbers:
- Forced run, point end to replay start: zero shared-generator draws; the generator stayed at the same count (index 26)
  throughout. The reaction state never started live.
- Plain run: the reaction starts 31 frames after the point's end; 4 team-pick draws at reaction start; the team motions
  are 52, 50, 51 and the plain motion 44.
- Replay of the forced run: reactions start 31 frames after the replayed point's end; plain motions 45, 44, 45, 44; no
  reaction-start draw.
- Replay's cut-away: eye about (1.53, 0.86, 20.52); live cut-away: eye about (0.94, 0.86, 20.64).
- Live post-point before the replay started: 38 frames. Replay's post-point to next serve set-up: 154 frames.
- Earlier logs from B1034 (`context/b1034/`) gave the instant-replay voice keys and the 38-frame replay start.

Open-question runs (`context/b1051/probe2.py`, `probe3.py`; logs in `context/b1051/run2/`, same rally, slot 4). They log
each tick the replay flags, the board's display and the line call, and the generator's count:
- `plain.txt` / `force.txt`: the board's pause ends 30 ticks after the point's end. Forced, the replay is committed on
  the next tick and its first picture comes 7 ticks later. Plain, the board switches to its new-score display 23 ticks
  after its pause ends. Forced, the live board never switches. In the replay it switches 23 ticks after the replay's
  own pause ends.
- `forcesq.txt`: a □ sent one tick before the pause ended landed late. The own replay played as forced, so a press
  after the commit tick changes nothing.
- `forcesq2.txt`: □ tapped every 3 ticks around the pause end. The tap landing on the pause-end tick cleared "coming"
  as the replay was committed. The replay played as a □ replay from the serve, not as the game's own (its post-point
  came 227 ticks later than the forced run's). In its post-point: plain motions 45, 44, 45, 44, no draw at reaction
  start, and one draw at reaction frame 5.
- The finish banner was not raised in any of these runs. The point had no line call but was not won outright, so the
  banner part of R1 is read from the original's logic only.

## Open questions

none
