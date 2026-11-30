# R15: Hot Shots Challenge mode (spec)

F tasks from SPEC.md section 12 are queued (F12–F15, R16); review the "Not verified" list below.

R15 writes down the original's Challenge mode as a spec for a clean-room port. Nothing is copied from the disc;
the numbers were read from the user's own disc at analysis time.

Files:
- `research/journal/2026-11-29-r15-challenge-mode/SPEC.md`: the full spec. Ends with `## Open questions` (none).
- `research/r15_challenge_table.py` (untracked, not committed): reads `challenge.csv` (Shift-JIS, from the disc, not in
  git) plus the menu's message list (pickle, used only for court names) and prints the 66-row match table as markdown.
  Usage: `python3 research/r15_challenge_table.py challenge.csv message-list.pkl > table.md`.

## What was decoded

- Match table: 66 matches, 39 cells each (SPEC section 2): rank, wins to rank up, singles or doubles, court, sets
  and games, prerequisite matches, grade/handicap/camera/markers rules, up to three opponent groups, one reward.
- Ladder: ranks 0-6. Rank up after the wins-needed count of cleared matches. Rank 6 is 28 matches that only unlock
  costumes and never raise the rank.
- Availability: locked, new, seen, cleared, recomputed from saved progress (section 3). A new profile can play 0 and 1.
- Win and loss rules (sections 5, 8): only a first win pays; the rank-up and "n more wins" messages; losses count
  per match and two losses ease the match.
- Loss levels: from two losses the grade limit, handicap, fixed camera and markers-off rules drop, and each opponent
  swaps to a weaker computer player; a third loss raises a loading-hint flag.
- Rewards and item list: 72 items in six categories (section 7). Owned at the start: Ashley, Cody, umpire 0, courts 0,
  3 and 5.
- Match setup (section 4): format, sets and games, court and umpire draws, computer-player slots and their setup word.
- Bags (section 6): per-mode court and umpire bags, uniform draw among owned, unused entries.
- Hint picker (section 11): 38 hints, per-mode seen bits (Challenge and Training share one), Challenge overrides
  (doubles hints 28 and 29, third-loss hint 33, hint 32 above rank 5), hint 0 override in every mode.
- Proposed F split (section 12): F-a data and progress, F-b match setup, F-c screens, F-d loading hints. The tier and
  career stats are a follow-up R task.

## Not verified / not 1:1

- Which characters count as beginner or intermediate for the grade restrictions (rows 16, 24, 28, 30, 35, 36). The
  spec does not establish the grade of each character.
- Whether the forced-level byte of the setup word (spec byte 3, always 0) is always 0 in Challenge. Read from code,
  not observed over PINE.
- The doubles slot-to-team mapping. Not checked against the running original.
- The exact save layout. Only the meaning of each saved value is specified (section 9); the remaster's JSON layout
  is ours to design.
- Rank-up message details: the wording and placement of the "class up" and "n more wins" messages are not confirmed
  against the original screens.
- The doubles hint flag behind the hint 28/29 override. Taken from code, not seen in play.
- Tier and career stats scoring: not specified (section 8 point 3 points at it). Follow-up R task.
- Strategy swap direction: the 1/2 values in the csv are stored swapped (defensive/attacking). Not observed in play.
