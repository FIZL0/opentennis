# B832c Gauntlet: pick characters once

Before, Play on the Gauntlet Ladder reopened the character select every match, even right after Setup's Play had just sent you through it. Now the picks are made once per run.

## What changed

- Setup's Play opens the character select once, as before. Readying returns to the Ladder with the run begun.
- The Ladder's Play launches the rung's match straight away on the run's picks: character, costume, hand, and in doubles the partner (a second human's pad seat is kept).
- Select / C on the Ladder (legend "Characters", local runs only, not team-up online runs) opens the character select on the run's current pick with the opponent locked, as Play used to. Readying there launches the match with the new pick (F26 behaviour: the foe is redrawn if it clashes). ○ goes back to the Ladder with the picks unchanged.

## Code

- `crates/hst/src/play/main_menu/gauntlet/step.rs`: `gauntlet_rung_play` is new; `gauntlet_rung_pick` now runs on Select; the Ladder legend changed.

## Tests

- New `crates/hst/src/play/main_menu/gauntlet/tests_rung_play.rs`:
  1. Setup → pick → Ladder → Play launches with no roster, over two rungs.
  2. Select opens the select; ○ returns to the Ladder.
- Existing tests in `gauntlet/tests.rs`, `tests_doubles.rs`, `tests_mods.rs` and `tests_rules.rs` moved from "Play → select → ready" to "Play launches" or "Select → select".
- `tools/check.sh -p hst main_menu`: 589 passed.

## Not verified / not 1:1

- Gameplay: none. The menu flow is ours to design (PLAN.md).
- Not tried live in the running game; checked only through the menu tests.
