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
  to end and the replay delay counts as "coming".
- **Own-replay point**: from that replay decision until the next serve's set-up, including the replay itself and its
  post-point.
- **Own replay**: the replay that the decision above starts. A replay asked for with the square or triangle button is
  not an own replay, and nothing in this spec applies to it except where a rule says so.
- **Reaction**: the players' celebration or dejection after a point, with its motions, team pick and voices.
- **Reaction frame N**: N frames after the reaction started (frame 0 is the start).
- **Post-point**: the stretch after a point ends, before the next serve is set up.
- **Shared generator**: the one random generator that the match and the reactions draw from. "Draws" are the number
  of values taken from it. The generator is restarted at each serve set-up.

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

R2. Without an own replay (a normal point, or a replay asked for with square or triangle), the reaction starts 31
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

R5. After the own replay, the match goes on from the replay's post-point. The replay runs its post-point to its own
end: measured 154 frames from its point's end to the next serve set-up. Compare the 38 frames of live post-point that
run before the replay starts. Then the next serve is set up. The players react once, in the replay; the live reaction
never happens, before or after. The shared generator is restarted at each serve set-up (the count goes back to a small
value in both runs), so the post-point's draws do not carry into the next point.

Ordering summary for one own-replay point:
1. Point ends; replay decision made. Live post-point: nothing runs (R1).
2. Scoreboard pause ends, replay delay passes, replay starts.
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

## Open questions

- Other objects also check "own replay coming": the umpire skips one voiced line during it, and one other listener
  ignores a message during it. These are presentation only and were not measured. Leave them to a follow-up if they
  are heard to differ.
- Whether a square press during "own replay coming" does anything. The post-point step is idle then, so nothing is
  expected, but it was not tested.
- The replay's cut-away framing (R4) need not match the live one. It has not been checked whether our replay framing
  matches the original's replay framing.
