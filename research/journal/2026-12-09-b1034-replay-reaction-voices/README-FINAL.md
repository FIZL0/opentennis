# B1034 — instant replay: reaction voices play twice

## Task

In an instant replay the server's celebration voice plays twice: once live, and again in the replay's post-point.
User report 2026-12-09, follow-up of B1025. Presentation only: no sim RNG draw changes and no match timing change.

## What the original does

Measured on PCSX2 save slot 4, doubles. Probe: `context/b1034/probe.py` (scratch, not in git). Outputs are in
`context/b1034/`. The probe logs, per frame, the post-point phase, the replay flags, and each player's reaction
frame, state, motion and voice handle, plus the sound command ring.

**Replay asked with the replay button (square):**

- The replay re-runs the post-point reactions with the replay flag off.
- Player 3's cheer was voiced live at reaction frame 5, and again in the replay.
- The live voice's key-on comes about 15 frames late. Square was pressed 8 frames after frame 5, so the live
  key-on never happened.
- About 5 frames after the replay's set-up, the original keys off every sounding voice (fast release, then
  key-off on all channels), cuts gallery and court sounds, and drops pending sequences.

**The game's own replay (forced at point end through the replay flags):**

- The live post-point has no reactions at all.
- The replay starts 38 frames after the point.
- The replay's post-point reacts with plain motions (no doubles team-reaction draw) and voices once, with a
  different sample (the instant-replay key), and no key-on lag.
- A court SE at reaction frame 3 plays only in the replay.
- Voices key off 15 frames after the replay's set-up.

**Both cases:** crowd, gallery and court sounds in the post-point play both live and in the replay.

## Reproduction

New test `crates/hst-play/src/play/instant_replay/voice_tests.rs`,
`own_replay_voices_each_reaction_once_in_the_replay`. It uses line-ups [6,1] and [8,0] and runs 6 points with the
game's own replay forced early in the post-point.

On the base commit it failed:
`[6, 1]: voiced live with the game's own replay coming: [... program 8 key 0 ..., program 7 key 2]`.

## Fix

- `instant_replay::own_replay` now says whether the game's own replay is coming (decided, not yet playing) or
  playing.
- `reaction_voices::step`: with the own replay coming, the reaction still picks its voice and makes its random
  draws, so match state stays identical. The line is not pushed, so nothing is heard live.
- In a replay (own), the pick uses the replay keys (cheer key 0, groan key 2). That draws the same count, so the
  RNG is unchanged.
- Found while testing: our replay's post-point never voiced any reaction. At reaction frame 5 the camera is still
  the replay camera (the wide broadcast angle), not the post-point shot that the live view test looked at, so the
  view test failed for every player. The same symptom is noted in the B1036 journal.
  Fix: a sound-side `LiveViews` resource keeps the live point's per-player view verdict at frame 5. It is cleared
  at the next live serve, and a replay reuses it.
- Replay start now cuts the reaction lines still sounding or queued: `reaction_voices::cut`, called from
  `instant_replay::start`. `emote::play_lines` records reaction line ids in a `Sounding` resource. This matches
  the original's key-off, so a cheer voiced just before square no longer rings on into the replay and then plays
  again.

## Tests

- `voice_tests`: after the fix, every forced run has no live line and its replay lines use the replay keys.
  All 12 line-ups explored are voiced in the replay.
- `reaction_voices` `a_replay_start_cuts_the_reaction_lines`: bare mixer. The line stops, and another sound keeps
  playing.
- `tools/check.sh -p hst-play`: instant_replay 24 passed, reaction_voices 3, emote 19, replay 59. No warnings.

## Not verified / not 1:1

- Cut timing: ours cuts at the replay's start. The original keys off 5 frames after square, or 15 frames after its
  own set-up.
- Only reaction lines are cut. The original also cuts crowd and court sounds, and drops every pending sequence.
- With the own replay coming, our live post-point still animates the reactions (silently) and makes the doubles
  team-reaction draw. The original runs none of that. This changes the sim, so it is out of this task's
  presentation-only scope. See B1051.
- The court SE that the original plays only in the own replay's post-point still plays live in ours.
- The replay's per-player view reuses the live verdict instead of re-running the original's test against the
  replay's camera. Not checked frame by frame on PCSX2 for a square replay.
- No side-by-side listening on the desktop build.

## Follow-ups

- B1051: the live post-point runs no reactions and skips the team-reaction draw when the own replay is coming.
  Also covers the camera and order of the frame-5 view test in the replay.
