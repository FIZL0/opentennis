# F12: Challenge data and progress

F12 puts Challenge mode's data and rules into code, following the R15 spec (`research/journal/2026-11-29-r15-challenge-mode/SPEC.md`).
Nothing calls it yet: F13 (match setup) and F14 (screens) will.

## What landed

- `crates/hst-data/src/challenge.rs` reads `challenge.csv` from the user's disc at run time. It sits in the menu text
  archive (`MENU/MENU30C.XB`); the entry is found by the end of its name, because entry names start with a relative
  `..\` prefix. It gives 66 `Match` rows: rank, wins needed, the two matches it waits on, singles or doubles, court,
  sets and games, grade/handicap/camera/markers rules, opponents (with their AI row), formation, costume, handicap,
  weak row, and the reward as an `Item`. The table's formation values 1 and 2 are swapped to the formation number
  (1 attacking, 2 defensive). `Item` numbers the 72 unlockables in six kinds.
- `crates/hst/src/play/challenge.rs` holds `Progress`: the rank, each match's state (locked, new, seen, cleared), losses
  per match, an owned flag per item, the Free/Challenge/Training court and umpire bags, and the "don't give up"
  loading-hint flag. The rules are pure functions:
  - `refresh`: which matches are available (spec section 3).
  - `cleared_count`, `help_level` (section 5).
  - `entry`: what starting a match records (section 4). A reward already owned is dropped.
  - `lose`, `win`: rank-ups, the "n more wins" count, rewards (section 8). An umpire reward becomes the next random
    umpire in every mode's bag.
  - `draw_court`, `draw_umpire` (section 6): the caller supplies the pick from the game's generator.
  - Owned costumes, in the select's order (section 7).
  - JSON save text, with `load` and `save`.
- Save store: `save_game::challenge` (`saves/challenge.json`, page storage in the browser) sits beside Gauntlet's in
  `crates/hst-play/src/play/save_game.rs`. The save module and its disk and directory helpers live in hst-play. The
  task line named `crates/hst/src/save_game.rs`, which was not created because no such module exists in the hst crate.

## Tests

- `crates/hst-data/tests/challenge.rs`: the disc table has 66 rows. Per-rank counts are 5, 5, 6, 8, 8, 6, 28. Wins
  needed are 4, 4, 5, 6, 7, 6, 0. Every item is paid once. Spot checks against spec rows.
- Unit tests in `crates/hst/src/play/challenge.rs`, named `challenge_*`, run on all 66 rows read from the disc:
  availability before every win while clearing the whole ladder, rank-ups, replays paying nothing, losses, help level
  and hint on every row, rewards dropped when owned, bags, costumes, and a save text round trip.
- Run: `tools/check.sh -p hst-data challenge`, `tools/check.sh -p hst challenge`.

## Not verified / not 1:1

- Nothing here was checked against the running original over PINE. The rules are the spec's (R15), tested against the
  disc table only. The original's save layout is not reproduced: ours is JSON by meaning, as the spec allows.
- The "don't give up" flag is raised on exactly the third loss of a not-yet-cleared match (spec: "the third loss").
  A later loss does not raise it again. Not observed in play.
- Refresh with the list shown turns new matches seen in the same call (spec section 3 order). The screen gets back the
  list of matches that were new, so it can mark them. Whether the original ever draws a "new" mark is not checked.
- The umpire unlock sets every mode's umpire bag (Free, Challenge, Training) to "every other umpire used". The spec
  says "the bags are reset", taken as all three.
- The loading-hint seen bits (38) and the tier and per-character career stats from spec section 9 are stored in
  `Progress` (older saves read back with them empty) but nothing sets them yet: the hint picker is F15's (loading
  hints), the tier and stats scoring research task R16's.
- A loss is not counted for rank 6's matches, keyed on the match's rank as the spec says (the same as "wins needed
  0" in the shipped table).
