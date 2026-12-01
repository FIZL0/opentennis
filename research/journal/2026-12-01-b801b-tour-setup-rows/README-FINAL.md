# B801b Tournament setup: no scroll while typing, Settings-style rule rows

## Problem

- With the on-screen keyboard up (pad, or touch typing a player's name), the setup list scrolled as the cursor moved round the keys. The list followed the menu cursor, which at that point is the key index, not the line being typed.

## Fix

- `tour_screen::list_row`: while the keys are up, the list follows the line being typed into (`tour.row_back`).
- Keys and stick already went only to the keyboard (`osk::step` takes every press). Only the drawing followed the wrong index.
- The page's background (wall, title) never scrolled and still doesn't.
- Typing into the line itself with no on-screen keys is unchanged: up/down still keep the name and move, as before. This is deliberate (F8).

## Rule rows

- Draw Size, Courts, Final On, Sets, Games and Computer Matches now draw with `options::stepper_row`, a new helper in `options.rs`.
- It matches the Settings page: label pill (yellow on the cursor) and a left/right stepper showing the value. The value box is 130 wide (200 for long values such as court names), and the row is capped at 45% of its width.
- Pointer/touch: pressing the row itself steps it on (✕, as before). Pressing the stepper's left or right half sends ←/→.
- Left/right on a pad or keys steps the row directly. The setup has no Settings-style "pick the row first" edit mode; the tournament screen always stepped directly, so the setup keeps that.

## Tests

- `tests/tour_setup.rs` (main_menu):
  - `typing_leaves_the_scroll`: a 16-name setup, typing on the keys for a line near the foot. Moving, typing and deleting leave every drawn quad under the keyboard identical. Fails with the old code.
  - `left_right_step_a_rule`: ←/→ step Sets. Tapping the stepper's halves picks the row and steps it.

## Shots

- `HST_MENU=tour-setup tools/shot.sh OUT.png`: top of the list.
- With `HST_KEYS` set to ArrowDowns then ArrowRight, and `--shot-at 18`: the rule rows, with Courts stepped to North Academy.
- Files are in `context/b801b/`, not committed.

## Release note

- Per AGENT.md, release notes are built from commit subjects at release time. No RELEASE_NOTES edit here. The B801a and B801b commit subjects say what the player sees.

## Not verified / not 1:1

- The setup is our own front-end screen (PLAN.md: menus don't have to match the original), so there is nothing to compare against the original game.
- Not looked at on a real phone or touch screen. The touch halves are proven by the hit test only.
- Narrow (portrait) layout not shot. The rows use the same helper, scaled to the list's width.
