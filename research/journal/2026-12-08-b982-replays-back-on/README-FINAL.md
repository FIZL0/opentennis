# B982 — instant replays are back on, and a replay never touches the score

Ours. Turns instant replays back on (switched off 2026-10-12 after the old report B127: after a game-winning point,
partway through the replay the score went back to deuce and the match carried on as if the game was never won).
The task was to make sure a replay never touches the score.

## What changed

- `crates/hst-play/src/play/instant_replay.rs`: removed the off switch (`REPLAYS = cfg!(test)`). Replays now run in
  the app, not only in tests.
- Same file, tests: new `a_won_game_stays_won_through_its_replay`. It is a 1-set, 4-game bot match, singles and
  doubles, run through more of the match's sim systems than the older replay tests: the umpire and sound timing the
  point-over waits on, body hits, court figures, reaction roots, the flare tick, and the doubles AI scratch.
  After every game-winning point it presses □ once, once the board has paused, which asks for that point's replay.
  At each replay's end it checks that the score (points, games, sets) and the whole match state equal what the point
  left, that each □ asked for exactly one replay, that the games played never drop outside a replay for the rest of
  the match, and that the match reaches its end with the match point's own automatic replay.

## The loop found

Before the fix, with replays on, the new test failed with "a replay asked for itself again: left 2, right 1". One □
press replayed the same game-winning point over and over and the match never moved on. Each loop showed the score as
it was before the point, because the replay restarts at the point's serve. On screen, a won game kept going back to
the earlier score.

Cause: a replay plays back the pads logged from the point's serve up to the tick the replay was asked for. That last
logged pad holds the □ that asked for it. On the replay's last tick the button check read the pads after they had
been handed back to the devices, so it took that replayed □ as a fresh press and asked for the replay again.

Fix: read the tick's presses before handing the pads back. On the replay's last tick they come from the devices'
latches, as during the rest of the replay.

## Checks

- With the fix, the new test passes. Every replay ends with the score unchanged and the match plays to its end:
  singles has 3 asked game replays plus the match point; doubles the same.
- The other replay tests pass: 13 tests matching "replay" in hst-play, including the bot-match tests that compare the
  match after a replay with the match before it, field by field.
- In-game, a release build, bot singles match (`--sets 1 --games 1 --court 1 --pads -,-,-,-`), captured with `--shot`
  and timed screenshots. The match point replays on its own (log "instant replay 1: 591 ticks"), with the serve
  close-up and replay cameras, then the winners' ceremony and the result screen. Captures are in `context/b982/`
  (scratch, not in git).

## Relation to B127

The headless match never reproduced a replay that changed the score: the score was the same after every replay, with
and without the fix. The loop above is the one way found in which a replay kept dragging a won game back to its
earlier score. Whether it is exactly what was seen in October can't be confirmed, so the commit carries
`reproduced: no` for the original report. The loop itself was reproduced and fixed.

## Not verified / not 1:1

- No side-by-side with the original's replays in PCSX2. Reaching a replay in the original needs a match played to
  match point, or a human ace from a save state. Not done in this run.
- No ace replay captured. Aces only replay for a human server, and a `--shot` run has no human pads (it reads no pad
  or key), so it can't play an ace.
- The winners' ceremony started about 7 s into the 591-tick (about 10 s) match-point replay, during the replay's
  post-point. It looks fine by eye but has not been compared with the original.
- A court-0 shot run draws no court in any frame. Not replay-related; noted, not chased.
