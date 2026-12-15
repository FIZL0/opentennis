# B1051 — own instant replay: live post-point reacts and draws

## Task

Follow-up of B1034. With the game's own instant replay coming for a point, our live post-point still runs the
reactions: the motions, the doubles team-reaction draws from the shared generator, the AI reaction steps and the
voice draws. The original runs none of that live, and in the replay it skips the team-reaction pick. This one changes
the sim's draws, so it is not presentation-only.

This session is the spec phase. Per the clean-room rule in PLAN.md, it reads the decompile to find the gate and writes
no Rust. The port is the next session.

## What was done (spec phase)

- Decompile read to find the gate that stops the live reaction when the own replay is coming, and the frame-5 view
  test. Behaviour was written down in `SPEC.md` in this directory, in our own words, with no addresses or names from
  the decompile.
- PCSX2 probe on save slot 4 (doubles, four players): `context/b1051/probe.py`, run twice: `context/b1051/plain.txt`
  (no replay) and `context/b1051/force.txt` (the game's own replay forced as the point ends). Scratch, not in git.
- Nothing committed. No Rust touched.

## Findings

See `SPEC.md`. In short:

- With the own replay coming, the live post-point does nothing (no reaction, no shared draws), until the replay starts.
- In the replay's post-point the reactions start 31 frames after the point's end, with plain motions and no doubles
  team-reaction pick. The reaction voice at frame 5 draws once, with the instant-replay keys.
- The per-player view at frame 5 runs against the cut-away camera, not the replay camera.
- After the own replay, the replay's post-point runs to its end (154 frames) before the next serve. The players react
  once, and the generator restarts at the next serve.

## Spec phase 2: open questions answered (2026-12-09)

The open questions in `SPEC.md` are answered there, and that section now reads "none".

- The "umpire voiced line" from the first spec phase is really the finish banner ("Service Ace", "Return Ace",
  "Smash Ace", "Counter") and its sound. The original does not raise it live while its own replay is coming. It raises
  it in the replay. The scoreboard also does not switch to its new-score or change-of-ends display while the replay is
  coming. In practice the replay is committed first, so that never shows. The "other listener" is court 5's creature
  crowd, which our port already handles.
- □ while the own replay is coming does nothing before the board's pause ends. A □ landing on the tick the pause ends
  turns it into a □ replay from the serve, but the point keeps the own-replay skips (no team-reaction pick, voice still
  draws once at reaction frame 5). After that tick, □ changes nothing. This was measured on PCSX2 slot 4. Our port
  takes □ for all 7 ticks of the delay and drops the skips. That gap is in `instant_replay.rs` (`buttons`,
  `own_replay`), outside the task's listed files (filed as B1058).
- The replay's cut-away is the point's only one. Its choice state (the next shot from each list, the orbit side) must
  move once, in the replay. The framing is checked by eye: a side-by-side screenshot at reaction frame 5.
- New probe runs: `context/b1051/probe2.py` and `probe3.py`, with logs in `context/b1051/run2/` (plain, force,
  forcesq, forcesq2). Scratch, not in git.

## Reproduction

The probe, not a test: `context/b1051/probe.py` against PCSX2 save slot 4, once with no replay and once with the own
replay forced at the point's end. Compare the generator's draw count and the reaction start frame in
`context/b1051/plain.txt` and `context/b1051/force.txt`.

Our side: the live reaction under the own replay is described in the B1034 journal (`react` runs live; B1034 only
muted the voice). A failing test belongs to the port phase.

## Not verified / not 1:1

- Only one rally, on slot 4, in doubles. The 31-frame and 154-frame counts come from that rally. Singles not probed.
- The finish banner and scoreboard-display parts are read from the original's logic only. The measured point had no
  banner, and the replay started before the board would have switched.
- The voice keys in a □-turned own replay (instant-replay keys) are read from the original's logic. The run logged the
  draw, not the keys.
- △ asking again in a replay's post-point (spec R7) is read from the original's logic only and left out of the port.
- Our replay's cut-away framing against the original's is left to the port phase's by-eye screenshot check.

## Next (port phase)

Implement from `SPEC.md` and the recordings in `context/b1051/`, with the decompile locked (`.cleanroom`,
`tools/guard_decomp.py`). Files: `play.rs`, `reaction_voices.rs`, `cutaway.rs`, and
`instant_replay/resume.rs`, plus the task's own files. Also:

- filed as follow-ups B1058 (□ in the replay's wait) and B1059 (finish banner), outside this task's files;
- the cut-away choice state moved once per own-replay point.

Prove it with a test on our sim:

- no reaction, and no shared-generator draws, live while the own replay is coming;
- plain motions and no team pick in the replay's post-point, with the voice still drawing once;
- one reaction only across the own replay and the live continuation after `resume::put_back`;
- the frame-5 view test runs against the cut-away camera.

Drop `LiveViews` once the view test uses the cut-away camera.

## Port phase (2026-12-09)

### What landed

When the game's own instant replay is coming, the live post-point holds its reaction back. The replay is decided at
the point's end, with the Instant Replays setting On and the replay not playing yet. While it holds:

- no reaction motions;
- no doubles team-pick draws;
- no reaction voice, and no draws for it;
- no live cut-away. The cut-away director's choice state moves once, in the replay;
- the finish banner is dropped live. The replay raises it.

Code: `instant_replay::own_coming`, `own_point`, `hold_banner`. The gates are in `play.rs`: `react_first`, the
post-point step in `simulate`, and `react`. The team pick is skipped on an own-replay point.

In the replay's post-point, the reaction starts as usual. Every player uses a plain motion, with no team-pick draw.
The voice still draws once, at reaction frame 5, on the instant-replay keys (B1034).

The voice's view test now uses the camera the last frame was drawn with (`g.prev_view`). Its order against
`cutaway::step` no longer matters. In the replay, that camera is the post-point cut-away, on screen from reaction
frame 2. `LiveViews` is gone.

`instant_replay/resume.rs`: when a replay starts with the live post-point held back for it, the match goes on from the
replay's state once its pads are spent (R5). Players react once. The held case is `from_replay`. It is true when the
own replay is coming, or when the live post-point has passed the board's pause without reacting (for example, a □ on
the pause-end tick). If the replay ended the point another way (score, winner or event differ), the live match comes
back as before (B1028 safety). In that case it reacts late.

Tests adjusted:

- `instant_replay::tests::same` ignores the finish banner on an own replay.
- `a_won_game_stays_won_through_its_replay` skips the full-state compare for points whose live post-point was held.
  The score is still compared.
- Carry's test uses `same`.

### Reproduction (bug task)

New test: `crates/hst-play/src/play/instant_replay/own_reactions_tests.rs`, named
`own_replay_reactions_run_once_in_the_replay`. It runs a doubles bot match, with the own replay forced at each point,
as in PCSX2 slot 4's probe.

On main it failed. The live post-point reacted while the own replay was coming. Each live post-point drew 4 shared
draws before the replay (`[4, 4, 4]`). The replay's reaction start drew 4 more.

After the port:

- live draws are `[0, 0, 0]`;
- each replayed point has one reaction, and it is in the replay;
- the replay's reaction start has 0 draws;
- the motions are plain (44/45, as the original's 45, 44, 45, 44);
- without replays, each reaction start still draws 4 times, with team motions (52, 51, 49, 48 and so on).

Captures: `context/b1051/port/before.txt` and `context/b1051/port/after.txt`. The full hst-play suite passes (426
tests).

## Not verified / not 1:1

- No lock-step comparison with the PCSX2 slot 4 recording. The port is checked against the counts the spec measured
  there: zero live draws, 4 team draws on a plain point, no draws at the replay's reaction start, and plain motions.
  The test runs on our own bot rally, not the same rally.
- R4's side-by-side screenshot of the replay's cut-away at reaction frame 5, against PCSX2, was not taken. The
  cut-away's framing code is unchanged by this task (B996). Only when it runs has changed.
- In our port, the cut-away shot can orbit between reaction frames 2 and 5. The test shows it. The original held still
  there. The view test uses the last drawn frame, as R4 says.
- R5's 154-frame replay post-point length was not measured on our side.
- The live scoreboard's new-score display is not held explicitly. Our replay starts 8 ticks after the board's pause.
  The new score would show about 23 ticks after it. So it never shows live. The umpire's score call at the pause end
  still runs live.
- □ during the 7-tick wait still asks for a replay and clears the own-replay mark. That replay makes team draws and
  uses the plain voice keys. Filed as B1058. △ (R7) is left as is, because it is out of scope.
- If an own replay ended its point differently, the live post-point comes back and reacts late, with team draws. This
  is the safety fallback. It has never been seen.
- The match point (no reaction there, and the umpire calls the match) now also goes on from the replay. So its finish
  banner shows in the replay. The original's match-over phase is not ported.
