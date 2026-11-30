# R16: Challenge tier and career stats (spec)

`SPEC.md` here is the spec for the two values R15 left out: the tier (steps up by one on a win against a stronger
first opponent; a 16th step once all 14 characters have an 80+ best score) and the per-character career stats
(played, best score, grade 0..5, updated after every rank-6 Challenge match, win or loss). Ends with `## Open questions`.

How it was found: the end-of-match function of the original's game overlay (the Challenge win branch, the
rank-6 branch and the end-of-match score block), the point-scored function that feeds the score sums, and the CSV row
parser that gives each opponent its roster tier. The roster tiers were read from a live state of the original over
PINE (state 5, rows 0..55) and are listed in the spec as the check values.

## Not verified / not 1:1

- The meaning of the `hand` 0/1 choice in a career entry key (two cells per character on the Challenge pick screen,
  chosen with left/right): only its value matters to the stored data, read from code, not observed.
- Whether the score sums are fed at every point or only at game-ending points (two feeding places in the original,
  one in the game-won path): read from code, not checked against a recorded match; the port checks the end-of-match
  percentage against the original.
- The "new record" and "tier up" message order on the result screen beyond what the spec says: read from code only.
- No Challenge match was played in the original for this task (no save with a rank-6 match ready): the career
  update and tier 16 rule are read from code, not observed.
