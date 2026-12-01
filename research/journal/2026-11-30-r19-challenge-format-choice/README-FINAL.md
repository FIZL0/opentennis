# R19 — Challenge Singles/Doubles choice

Finding: the original offers the Singles/Doubles choice only in the **Special Class** (14 cards, two matches each:
table matches 38+2k singles, 39+2k doubles). Classes 1-6 have one fixed-format match per card, no choice. Progress
is per match; Doubles needs the card's Singles cleared. Full spec: `SPEC.md`.

Evidence: F14's original-game screenshots (`context/f14/run1/e.png`, `f.png`, `g.png`: carousel with "Match Rating
Singles / Doubles", and the "Challenge at Singles / Challenge at Doubles" page) plus the match table.

Our list (challenge_screen.rs) shows rows of matches, which already plays both formats but without the card grouping
or the choice page. Follow-up queued as an F task.

## Not verified / not 1:1

- Classes 1-6: no screenshot of their card layout was taken; "no choice there" is read from the table (no twin
  matches), not seen.
- Meaning of the "Victory" badge, where the per-format rating is stored, and the unplayed/locked card looks: the
  saved game used had everything cleared (SPEC open questions).
- The decompile was not read for the list code (its functions are unnamed); this is from screens and the table.
