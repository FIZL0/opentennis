# F24b: Challenge Special Class cards and Singles/Doubles choice page

Spec: `research/journal/2026-11-30-r19-challenge-format-choice/SPEC.md`. Grouping and rating storage landed in F24.

## What landed

Code: `crates/hst/src/play/main_menu/challenge_cards.rs` (new), small hooks in `challenge_screen.rs` and `setup.rs`.

- Special Class tab: one row per card ("Card 2 vs Cody") instead of 28 match rows. Right side has two lines, "Singles 71 pts" and "Doubles 54 pts", from the best Match Rating (`Progress::best_rating`). Shows "-- pts" until a rating is kept, and "Doubles locked" while the Doubles match is locked. A card is green once both its matches are cleared. A locked card shows "???" and LOCKED, like a locked match. Rows not paired into a card still list as plain matches.
- ✕ on a card opens a new choice page (`Page::Choice`). It shows the title "Card N vs Name", the card (face, name, "Special Class - card N of 14", VICTORY badge once both matches are cleared, MATCH RATING Singles and Doubles lines), and two buttons: "Challenge at Singles NN pts" and "Challenge at Doubles NN pts". Up/down/left/right moves the highlight. The conditions panel sits beside the card (wide) or under it (narrow or portrait) and follows the highlighted format.
- A locked Doubles button is dim, reads "Doubles: clear the Singles match first", and cannot be highlighted.
- ✕ goes to the normal roster for that match (for a team-up host, the team's match). Back from the roster returns to the choice page. ○ on the choice page returns to the list on the card's row.
- Shot names: `HST_MENU=challenge-special` and `HST_MENU=challenge-choice`.

## How checked

- New test `challenge_cards_choice_page`: list rows per card, a locked card refuses, a locked Doubles button can't be highlighted, roster and back, Doubles opens after Singles is cleared, back returns to the list.
- Existing `challenge_cards` and `challenge_screen` tests still pass. `tools/check.sh -p hst challenge_` passed (54 tests).
- `--shot` of both pages at 1280x720 (16:9), 960x720 (4:3) and 600x900 (portrait). No overlap at any size. Screenshots are in `context/f24b/run1` and `context/f24b/run2` (not committed).

## Not verified / not 1:1

- Menu look is ours, which the rules allow. It is a list row and a page, not the original's carousel with numbered dots. The original's "Review the match conditions on the left" prompt is replaced by our own help line.
- The VICTORY badge shows only when both formats are cleared. The spec's open question (both, or Singles only, counts) is unresolved. Every card seen was cleared, so the other case was not seen.
- An unplayed button shows "-- pts" and a locked card shows "???". The original's look for these was never seen (spec open question).
- The locked Doubles button's look is not in any shot, since the sample card was open. It is covered by the test only.
- No PINE or oracle check. This is front-end only, with no gameplay change.
