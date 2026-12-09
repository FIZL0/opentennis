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

## Reproduction

The probe, not a test: `context/b1051/probe.py` against PCSX2 save slot 4, once with no replay and once with the own
replay forced at the point's end. Compare the generator's draw count and the reaction start frame in
`context/b1051/plain.txt` and `context/b1051/force.txt`.

Our side: the live reaction under the own replay is described in the B1034 journal (`react` runs live; B1034 only
muted the voice). A failing test belongs to the port phase.

## Not verified / not 1:1

- Only one rally, on slot 4, in doubles. The 31-frame and 154-frame counts come from that rally. Singles not probed.
- The umpire's voiced line and one other listener also check "own replay coming". Not measured; see the open questions
  in `SPEC.md`.
- A square press during the coming window is untested.
- Our replay's cut-away framing need not match the original's, and that has not been checked.

## Next (port phase)

Implement from `SPEC.md` and the recordings in `context/b1051/`, with the decompile locked (`.cleanroom`,
`tools/guard_decomp.py`). Files: `play.rs`, `reaction_voices.rs`, `cutaway.rs`, and `instant_replay/resume.rs`, plus the
task's own files. Prove it with a test on our sim:

- no reaction, and no shared-generator draws, live while the own replay is coming;
- plain motions and no team pick in the replay's post-point, with the voice still drawing once;
- one reaction only across the own replay and the live continuation after `resume::put_back`;
- the frame-5 view test runs against the cut-away camera.

Drop `LiveViews` once the view test uses the cut-away camera.
