# B1081: Gauntlet new run card rows too small

## Asked

Gauntlet's New run settings rows (Start rank, Sets, Games, Offbeat Rules, Mod opponents) were far too small to read on a phone. The user's screenshot was an iPhone held sideways (2622x1206). Draw them at the same size as other menu rows, with the `< value >` big enough to tap, fitting the card at any aspect ratio.

## Reproduced

Yes. The new test `gauntlet/tests_card_rows.rs` measures the drawn row hit rects. On the base code it failed:

- 4:3 at Menu Size 1: rows 29 units tall.
- Phone on its side (874x402, notch insets): 17 units at Auto Menu Size (1.15), 8.3 units at Menu Size 1.3 (matches the screenshot).
- Other menus' rows are 36 units tall.

## Cause

`page::setup_rows` split whatever height was left in the card between the rows (pitch = room / n, no minimum). The words were sized from the row height (45%).

## Fix

`crates/hst/src/play/main_menu/gauntlet/page.rs`:

- Rows are 36 units, with 13/15 text (12/14 in two columns).
- `card_layout` picks, in order: one column under the full header where the rows fit; else a compact header (no "NEW ... RUN" title, 30-unit faces, smaller foot) with the rows centred in the room; else two columns (first half down the left).
- `page_geo` on a short wide page (card under 250 units) narrows the ladder to 130 so the card is wide enough for two columns, and puts the card 8 units over the buttons instead of 16.
- Each row has its own `<` and `>` tap squares (at least 36 wide), sending ← / → for that row. A tap on the rest of the row still steps it on. Offbeat Rules has only `>`, since it opens its box.
- The hand cursor shows only on first-column rows.

## Checked

- `the_card_rows_are_menu_sized_on_every_shape`: 4:3, 19.5:9, 21:9, 9:19.5 at size 1; the phone at 1.15 and 1.3; singles and doubles; Mod opponents on. Every row is at least 32 tall, inside the card, with `<` and `>` tap-sized.
- `a_tap_on_the_arrows_steps_the_value`.
- All 62 gauntlet tests pass.
- `--shot` with `HST_MENU=gauntlet-setup-doubles` at 4:3 (1200x900), 1950x900 and 1300x600 at Menu Size 130 (a scratch settings folder). Shots are in `context/b1081/run1/` (after-4x3, after-195x9, after2-4x3, after2-phone130). They are not in git.

## Not verified / not 1:1

- Not run on a real phone. A desktop window at Menu Size 130% stands in. The shot's window had no notch insets or touch pad; the unit test covers the phone shape with insets.
- The 1300x600 shot had no mod installed in its scratch settings folder, so it showed four rows, not five. The five-row two-column case is covered by the unit test only.
- Faces showed blank in one shot (textures not loaded in the first frames), as before this change.
- Menus don't have to match the original (PLAN.md), so nothing was compared with the original game.

## Review

A spec review found that the ‹ tap square could reach over the end of a long label. It now starts just left of the
value. The test also covers an upright 9:19.5 window at Menu Size 1.5. The test's minimum is 32 units, not 36: on a
phone at Menu Size 1.3 with five rows in two columns, the rows come out about 34.5 units tall. In two columns the words
are 12/14 instead of 13/15 so the longest labels fit their column.
