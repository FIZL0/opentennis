# F64 — Who's playing?: Right/Left cross between the people list and the panel

## What changed

On the wide Tournament setup page (people list on the left; count, Singles/Doubles, cup size, rules and Draw in the panel on the right):

- Right on a person, a recent name, or "+ Add name" moves the cursor to the panel row nearest in height.
- Left on Draw moves the cursor back to the people-list line nearest Draw's height.

Before this, the panel was reachable only by scrolling down past the names.

Unchanged: the narrow layout (one list), and an online guest's page.

"Nearest in height" is measured where each line sits with the cursor on it, since the list scrolls to keep the cursor's line in view. The hand lands as close as possible to where it was.

The layout math (page area, the two columns, list row heights, panel rows) moved into small helpers in `crates/hst/src/play/main_menu/tour_screen.rs` (`columns`, `list_h`, `panel_rows`, `sides`, `across`). Both the drawing and the step use them, so they can't drift apart. Drawing itself is unchanged.

## Test

`right_crosses_to_the_panel_and_left_back` in `crates/hst/src/play/main_menu/tests/tour_setup.rs` checks:

- Short list and 16-name scrolled list: Right on every name lands on a panel row, and the drawn hand is nearest of all panel rows.
- Left on Draw lands on the list, nearest.
- Long list: from there, returns to Draw.
- Left on Sets still steps Sets.
- Narrow layout: Right on a person stays put.

`tools/check.sh -p hst tour_setup` passed.

## Not verified / not 1:1

- This is a front-end screen, ours to design. There is no original to match.
- Left jumps back only from Draw, not from the rule rows (Singles/Doubles, cup size, courts, final, sets, games, computer matches). Those rows keep Left/Right for stepping their value (B801b, an existing test). A tap on a stepper's left half reaches the menu as the same Left press as a key, so Left can't jump from them without breaking taps. That fix would sit in the pointer code, outside this task's files. From a rule row, Down to Draw then Left, or Up past the first rule, gets back to the list. The task wording ("Left jumps back") asked for more; flagged for a decision.
- Not driven in a live window with keys. The test checks the drawn hand positions instead.
