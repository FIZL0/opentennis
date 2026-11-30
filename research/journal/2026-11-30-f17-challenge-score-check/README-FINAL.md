# F17: Challenge score check (rank-6 matches in the original)

## What

We checked the Challenge score sums from F16 against the original game.

The check compares `ScoreSums` in `crates/hst/src/challenge_career.rs` with the Match Rating that the original
shows on its end-of-match Stats screen ("Match Rating/100 pts").

A new test, `ratings_match_the_original`, does the check. It needs a fixture file, `fixtures/challenge/f17_ratings.txt`.
Without that file the test skips.

Two scripts made the recordings and the fixture:

- `research/journal/2026-11-30-f17-challenge-score-check/scripts/f17_challenge_match.py` plays a match from a save state over PINE. It taps Circle for P1 and logs every
  score change. It can set P1's point count at a game's first serve. It can poke the sums after a load. It reads the
  values at the end.
- `research/journal/2026-11-30-f17-challenge-score-check/scripts/f17_fixture.py` turns those logs into the fixture lines. The lines hold the two ratings, the starting
  sums and the game count. Then they hold each game's point counts at game end.

## How the match was set up

The PCSX2 copy's save state 1 (Game Selection menu) has Challenge progress up to Special Class (rank 6).

The route was:

1. Main Menu.
2. Hot Shots Challenge.
3. Special Class, match 1 (vs Ashley, singles, 1 set of 6 games, shot markers off).
4. Ashley.
5. Start the match.

We saved to scratch slot 9 at the first serve.

Mashing Circle never wins a point for P1. So some games had P1's point count set at the game's first serve over PINE.
For example, P1 = 2 makes the game end 2-4. P1 = 3 gives a natural deuce game that ends 3-5. Both sides at 3 ends
the game 3-4. The game then plays the points out and feeds its own score sums.

The running sums were found in RAM by a value scan. We did not use the decompile for this. The scan found an
end-of-match stats block. It holds side 0's sum, average and rating, and side 1's.

## Recorded matches

All four were checked against the port. All four pass.

- Games 0-4, 1-4, 2-4, 3-5, 3-4, 2-4. The Stats screen shows 1P 30 / COM 70. Sums 260 / 600. Average 43.
- Games 3-4 five times, then 0-4. The Stats screen shows 39 / 61. Sum 375 over 6 games. The average is 62.5, which
  rounds up to 63. This run tells round-half-up apart from truncation.
- From the slot-8 state (5 games played, sums 210 / 500). Side 0's sum was poked to 245. The last game was 0-4.
  The Stats screen shows 29 / 71. Average 40.83, which rounds to 41.
- The same, with side 0's sum poked to 381. The Stats screen shows 39 / 61. Average 63.5, which rounds to 64.

Result: the rule in the spec (R16) and the F16 port match the original in all four. No code change was needed.

## Pitfall for future recordings

The final point of a match gets an instant replay. The replay restores the score from a snapshot taken at the start
of that point. If you poke the score of the match's last game at its first serve, the snapshot is from before the
poke. The replayed point then no longer ends the game, and the last game's sums are lost. Two runs showed 38 / 62
instead of 39 / 61 for this reason.

So poke only games before the last one. In a match with no pokes, the replay scores the same point again, and nothing
changes.

Also, an outside process killed this copy's virtual-pad server in the middle of a session. After that, `vpad.send`
blocked forever. We restarted it with `tools/vpad.py serve`.

## Not verified / not 1:1

- P1 only lost points in these recordings. So the fix that a winner gets at least 51, and the rating of a human win,
  were not seen.
- Every recorded game had the CPU as the game winner (m = 4 or 5). So a per-game percentage that needs rounding, such
  as a tie-break at 1-7, was not seen.
- Grades, the career entry update, a new record and tier 16 were not checked. The Stats screen shows only the rating.
  F16's other rules still come from the spec.
- Two of the four matches used poked sums, not sums from a match the game played out on its own.
- The fixture lives only in `fixtures/`, which is git-ignored. The test skips without it.
