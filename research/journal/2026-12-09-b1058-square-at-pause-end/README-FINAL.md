# B1058 — instant replay: □ during the game's own replay counts only at pause end

## Task

While the game's own replay is coming, □ (square) must not start a square replay early. The original takes it only
on the tick the scoreboard's pause runs out. The replay it starts then keeps the own replay's skips: no doubles
team-reaction pick, and the instant-replay voice keys. Presentation and timing only: no sim RNG draw change.

## What the original does

Spec: `research/journal/2026-12-09-b1051-own-replay-reactions/SPEC.md` R6, measured on PCSX2 save slot 4. The
measurement is the one in the B1051 run (`context/b1051/run2/forcesq2.txt`, scratch).

## Reproduction (before)

New test `square_takes_over_the_own_replay_only_as_the_pause_ends` in
`crates/hst-play/src/play/instant_replay/own_reactions_tests.rs`. Doubles bot match, own replay forced at the first
point, □ pressed N ticks after the pause end (a dry run finds N).

On main's code it failed both ways:
- □ on the pause-end tick started a square replay whose reaction start had own=None and drew 4 team picks
  (motions 52, 51, 49, 48: team reactions).
- □ 1 tick later still took over: replay start Toss instead of the game's own Highlight.

Captures: `context/b1058/before.txt`, `context/b1058/before-late.txt` (scratch).

## Fix

`crates/hst-play/src/play/instant_replay.rs`:
- While the own replay is coming (decided, rules allow it, not playing), the button check drops □ except on the tick
  the board's pause runs out.
- A □ taken there sets a new `own_point` mark on the instant-replay state. It is cleared at the next serve set-up
  that starts no replay.
- `own_point()` (team pick skip) and `own_replay()` (voice keys) treat a replay with that mark as the own replay's
  point.

After: the new test passes; all 27 `instant_replay` tests pass.

## Not verified / not 1:1

- The voice keys in the □ replay were not logged on PCSX2. The spec reads them from the original's logic. The
  port's test checks the flag the voices read, not a recording of the voices.
- The check is against the port's own pause-end tick, not a lock-step PCSX2 recording of this exact press.
- The □ hint on screen still shows during the 7-tick delay, though □ does nothing then. Not changed: presentation,
  not checked against the original.
