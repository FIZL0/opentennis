# F18 Challenge setup words reach the match

## What landed

- New match flag `--setup-words w0,w1,w2,w3`: each match slot's setup word (decimal, empty for none). Low byte the AI row, second byte the forced level, third byte the opening doubles formation (spec research/journal/2026-11-29-r15-challenge-mode/SPEC.md section 4).
- Challenge's launch (`challenge_rules`, crates/hst/src/play/main_menu/challenge_match.rs) always passes it: the first computer player's word (`Cpu::setup` from `Progress::setup`) in match slot 1, the second's in slot 3 (the menu-to-match order F14 checked over PINE), none for the human side, which plays its costumes' rows (F14's PINE run: the partner's word is its costume's row). A stale one in the player's flags is dropped.
- `play::challenge_setup::Flags` (F19's module) carries the words; the match's player loading reads a slot's word through `hst_sim::ai::Choice::new` and plays that AIParam row instead of the costume's (`challenge_setup::apply`, after the handicap). The first point's doubles formation pick (`doubles_ai::formations`) passes the word's third byte to `Team::pick` instead of 0 (`challenge_setup::formation`). No word: as before.
- A match lost twice therefore plays the weak rows, and a doubles row's attacking/defensive opening formation reaches the first point (two computer players; one time in five the pick staggers whatever the byte says, as the original).

## Tests

- `challenge_setup_lost_twice_passes_the_weak_rows` (challenge_match.rs): every table row, lost once and lost twice: the words reaching the match's flags carry the normal row once and the weak row (or the row's own when it has none) twice, the formation byte both times; at least one row's weak row differs.
- `challenge_setup_launch_every_row` (challenge_match.rs): every row's flags read back as the computer players' words in slots 1 and 3, none on the human side.
- `challenge_setup_words_reach_the_match` (challenge_setup.rs): a doubles match of four computer players with words: slot 3 (character 3) plays its weak row, character 3 one block down the AI table, different from its costume's; slot 1 keeps its row; over 64 placement draws on both sides of the stagger, slot 1 and its partner open in the word's formation 2 exactly where `Team::pick` says, and in 0 without words. Checked the test fails when the byte isn't passed.
- `challenge_setup_flags_from_args`: the flag parses and prints back.
- Note: the staggered formation's number is 0, the same as "no formation", so a match-level check that compares only one run's opening formation can pass by luck; the test drives the pick over controlled draws instead.

## Not verified / not 1:1

1. Not replayed against the original over PINE as a whole match: F14's PINE run already showed the original's slots and AI objects (row, level 3, strategy byte) for match 51; this task feeds the same words into our existing AI loading and formation pick, both already ported and tested.
2. The forced-level byte (second byte) goes through `Choice::new` for the row only; it is 0 in every shipped row (no handicap cell is set), so a forced level's other effects (the AI's level and starting reach) are not wired into the match. Nothing in Challenge sets it.
3. Challenge screens (F13) don't launch matches yet, so no player sees this until they land; no release note.
