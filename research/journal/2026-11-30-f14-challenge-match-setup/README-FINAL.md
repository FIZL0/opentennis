# F14: Challenge match setup

F14 builds a Challenge match from a table row and the player's Challenge progress.

## What it does

- `Progress::setup` (crates/hst/src/play/challenge.rs) takes a row and the progress and returns the match setup:
  - Records the Entry.
  - Court: fixed, or drawn from Challenge's court bag.
  - Umpire: the match's unowned umpire reward if it has one (no draw), otherwise drawn from Challenge's umpire bag. The court is drawn first.
  - Sets, games and format.
  - Grade, handicap, fixed camera. Markers-off is dropped at help level 1.
  - At help level 2, each computer player's setup word takes the weak row.
- Setup word = row, handicap setting (0 when none or dropped), formation, 0, little endian. Read by `hst_sim::ai::Choice::new`.
- `grade_of` / `grade_allows` use the character select's grid rows: beginner 0, 1, 2, 5; expert 8 to 11; the rest intermediate.

## Menu side

- crates/hst/src/play/main_menu/challenge_match.rs:
  - `Menu::challenge_launch(setup, you, partner)` puts the match on the menu players and venue, like the Gauntlet launch. The menu's `args` builds the flags.
  - `challenge_rules` replaces the player's own markers-off and handicap flags with the match's. Human-side handicap x1 gives one weight, x2 gives two, applied to the human and the doubles partner.
  - A costume left open (99, no shipped row) takes the lowest costume that the human side's same character doesn't wear.
- F13 (screens) calls these.

## Tests

`tools/check.sh -p hst challenge_setup`: 6 tests, all pass with the disc.

- Every row builds: format, sets and games, rules, one computer player per opponent group, setup words, and the Choice readback (row, level 3, strategy = formation).
- Every shipped normal row equals the costume's own menu row.
- Two losses swap to weak rows (same character). One loss drops only the rules. Cleared plays the table.
- Bag draws: each owned court once before repeats. An unowned umpire reward is the umpire with no draw; once won, it's the next random umpire.
- Grades.
- Launch flags for every row.

## PINE check

Run on our own PCSX2 copy. The slot copy's memory card has the ladder fully cleared.

- Path: Challenge mode, then Special Class card 7 (Kaito), then Challenge at Doubles = match 51 (Kaito costume 9 attacking, Gloria costume 9).
- Game Selection screen: Team A = 1P human + 2P COM partner. Team B = 3P, 4P COM.
- At match start, the menu player slots (RAM 0x2ef7f4 + 12 * i: character, costume, ..., setup word at +8):
  - Slot 1: Kaito costume 9, setup 0x0001002d (row 45, formation 1 attacking).
  - Slot 2: partner Jun costume 9, setup 0x2c (row 44, its costume's row).
  - Slot 3: Gloria costume 9, setup 0x36 (row 54).
  - Slot 0: the human.
- In the match, each AI object:
  - Player 1: level 3, strategy 1.
  - Players 2 and 3: level 3, strategy 0.
- So the forced-level byte stays 0 (level 3). The first opponent group is match player 1 and the second is match player 3. The partner is match player 2. This is the same menu-to-match order as our launch (menu 1P, 2P, 3P, 4P maps to match 0, 2, 1, 3).
- The spec's two open questions are answered. The grade question is answered by the select grid.
- Screenshots are in context/f14/run1/.

## Not verified / not 1:1

1. The match itself doesn't take setup words yet. A match lost twice still plays the normal rows, and a doubles row's opening formation byte isn't passed (the match passes 0). Filed as follow-up F18. Every shipped normal row equals its costume's row, so a match not yet lost plays the right AI.
2. Fixed camera ("Camera - same side") is carried in the Setup but no match flag exists yet. Follow-up F19.
3. Handicap cells (human side and per opponent) are 99 in every shipped row, so their mapping is untested against the original. Human x1 and x2 mapping to one and two weights on the human side (human and doubles partner) is our reading. An opponent's handicap goes only into setup-word byte 1, as the spec says.
4. A costume of 99 ("any") is in no shipped row. The lowest non-clashing costume is our choice.
5. The court and umpire draws use the menu's own random pick (the remaster's dice), not the original's generator. Menus and draws aren't gameplay RNG.
6. Spec section 5 says rules drop from help level 1. R15's README said "from two losses". F14 follows the spec (level 1). Not checked over PINE.
