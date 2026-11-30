# R16 spec: Challenge tier and per-character career stats

Behaviour of the original's two progress values that R15's spec left out: the player's **tier** and the per-character
**career stats**. Both change when a Challenge match ends. Words as in R15's `SPEC.md` (match, rank, rank-6 match =
a match whose "wins to rank up" is 0, row = a row of the roster data, whose number mod 14 is the character).
Read from the user's disc and from a live save state of the original; nothing is copied.

## 1. What is stored

- **Tier**: one number, 0..16, starting at 0. Shown as "Current tier" on the Challenge status panel and as the
  player's tier on the match screens (section 5).
- **Career stats**: 28 entries, 3 values each: *played* (0/1), *best score* (0..100) and *grade* (0..5), all start at
  0. The key of an entry is `2 × character + hand`, character 0..13 in the usual order and `hand` the 0/1 choice the
  Challenge character pick offers for that character (the player's left/right choice among that character's two
  cells on the pick screen). Only the `hand = 0` entries count for the tier 16 test (section 4); that is how the
  original reads them.

## 2. When the update runs

At the end of every Challenge match (the Challenge mode flag set, the normal end-of-match path):

1. **Tier step** (section 3), only if the player's side won, for every match type.
2. **Career update** (section 4), for rank-6 matches only. Note: not only after wins as the task text assumed: it runs **win or loss**, every time the match is played (a
   replay of a cleared match too), after the rank/reward/loss handling of R15 section 8.

Matches that are not Challenge matches change neither value.

## 3. Tier step

- Each opponent row has a **roster tier**: a number stored with the row in the roster data (0..15). The match's
  tier is the roster tier of the first opponent group's row (the character row of the first opponent group of the match; the weak-swap
  of a lost match does not change it, the table's own row is used).
- On a win: if the player's tier is below the match's tier, the tier rises by **one** (never more than one per
  match, never falls). The result screen then lists a "tier up" message (after the reward lines).
- Roster tiers seen in the original (rows 0..55, four groups of 14, each group in character order Ashley, Cody,
  Jun, Kaito, Momoko, JJ, Carol, Big Chief, Miranda, Kent, Lola, Will, Gloria, Suzuki):
  - rows 0-13: 0 0 0 4 3 1 5 6 8 9 9 10 7 3
  - rows 14-27: 1 1 2 7 6 2 8 9 10 10 11 12 9 5
  - rows 28-41 and 42-55: 12 12 12 13 13 12 13 13 14 14 14 15 13 12
  The port reads the number from the roster data of the disc at run time; the list is the check.

## 4. Career update (rank-6 matches)

Inputs: the human side's *score*, the winner, and the character (and `hand`) the human played.

**Score.** During the match, after every point is scored, two running sums grow and a point counter goes up by 1.
Let `a` and `b` be the two sides' point counts in the current game at that moment, `m = max(a, b)`:
side 0's sum adds `round(100 / m × a)` and side 1's sum adds `round(100 / m × b)` (in 32-bit floats: `100 / m` first, times the count, plus 0.5, truncated to an integer; the PS2 float ops of `hst_sim::ps2`; the count of the scoring side is at least 1 at the feeding place, so m ≥ 1 is expected). At the end: each side's average = `trunc(sum / points + 0.5)` in floats, and side 0's score =
`round(avg0 / (avg0 + avg1) × 100)`; side 1's = 100 − side 0's. Then, so that the winner always shows more than the
loser: if the winner's score is below 50 it is set to 51 and the loser's to 49; if it is exactly 50 the winner gets
51 and the loser 49. The human is side 0, so the stored *best score* compares the human's score after this fix
(a loser's is therefore at most 49).

**Grade** (0 worst .. 5 best), from the winner's score `w` (51..100):

| winner | w 51..64 | w 65..79 | w 80..100 |
|---|---|---|---|
| human wins | 3 | 4 | 5 |
| human loses | 2 | 1 | 0 |

**Update of the entry** (key from section 1): *played* := 1; *best score* := max(old, score); *grade* := max(old, grade).
If the entry was already *played* before this match and the new score is higher than the old best, the result screen
marks a new record (it shows nothing else for first plays).

**Tier 16.** After the update, if the player **won**, the tier is 15 and every one of the 14 `hand = 0` entries has a
best score of at least 80: the tier becomes 16 and, unless the tier step of section 3 already showed a "tier up"
message in this match, one is listed.

## 5. Where else the tier is read

On the match and result screens each player row carries a tier: a human in Challenge shows the saved tier (a human
whose player-row "computer-controlled" marker is set shows 17); a human outside Challenge shows 17; a computer player shows its roster tier.

## 6. For the port

A pure function on `(score pairs, winner, character, hand, match type, saved tier, entries)` returning the new tier,
entries and message flags; the running sums are a small counter beside the match's point events, tested against
recorded match results of the original (the end-of-match percentages the original shows).

## Answers to the earlier open questions

- **(b) When the score sums are fed**: only at the point that **ends a game**, never at the points inside a game. In
  an ordinary game (the 0/15/30/40 kind) a point that leaves the game running (including the deuce and advantage
  points) feeds nothing; the point that wins the game feeds both sides once, with the two sides' point counts of that
  game as they stand with the winning point included (the winner's count is the higher one, so `m` is the winner's).
  In a tie-break the same: only the point that ends the tie-break feeds (with the tie-break's counts); its inner
  points feed nothing. So the "points" counter is the number of games played, and the sums are per game.
  Both feeding places do the same thing (add each side's `round(100 / m × count)`, count the game); one is the
  tie-break end, the other the ordinary game end, and the tie-break one runs whether or not that game also ends the
  match. The fourth case, the match-winning point of an ordinary game, goes through the ordinary feeding place too,
  so every game of the match is counted, the last included.
- **(a) What `hand` means**: not needed for the stored data; the entry key just uses the 0/1 value the pick screen
  returns. The port keeps it as an opaque 0/1 value from the pick screen. (Whether it is the left/right cell is a
  front-end matter and does not have to match the original.)
- Checked by code reading only, not by a recorded Challenge match (see README).

## Open questions

none
