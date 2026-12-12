# B1150 — the character select's Confirm button was too small to tap on a phone

## Report
On a phone, the roster card's Confirm button was drawn smaller than a thumb and its tap area sat over the faces grid. Goal: a comfortable thumb target, at least as big as the costume's < > buttons (28 menu units), laid out at any aspect ratio.

## Cause (reproduced)
- New test `confirm_is_a_thumb_target` in `crates/hst/src/play/main_menu/roster/touch_tap_tests.rs`. It failed on main.
- iPhone on its side (874x402 logical px): the footer was 12.4 menu units high. The drawn button was about 15 units (footer plus 4 mockup px). Its tap area was MIN_TAP (35.2 units, 44 pt) tall and reached 23 units up over the faces grid.
- Failure: "[874, 402] false: the tap up over the faces: footer [-31.9, 297.9, 341.2, 12.4], band's foot 284.55: [238.9, 275.1, 70.4, 35.2]". The visible button was under half a thumb, and the invisible part of the tap sat over the faces' row.

## Fix
- `crates/hst/src/play/main_menu/roster/touch_band.rs`, `Columns::confirming`: when the card shows Confirm, its footer grows to MIN_TAP. The grid gives up the room beyond a heading and one row. A card already too short (a phone on its side) keeps its one peek row.
- The footer is applied in `Menu::card_columns` (layout, scrolling, hits) and in `roster.rs` `column` via `Menu::confirm_room` (a 3-line addition).
- `confirm` draws the button as tall as the footer (MIN_TAP). On a card too short for band, grid and footer, it reaches no higher than the band's foot, and at least LEAST_BUTTON (28 units, the costume buttons' size). Its tap is the button itself, or MIN_TAP high over the stats (which take no taps), never over the faces.
- Label grew from 15 to 18 mockup px.

## Check
- After: `confirm_is_a_thumb_target` passes on iPhone landscape, iPhone upright (390x844) and a 4:3 tablet (1024x768), with the band whole and folded (scrolled).
- The Roster lab test `p1_picks_by_tap_and_confirm` (a tap in the Confirm button's middle picks) still passes.
- Whole hst crate: 1028 tests pass.
- Pictures from the Roster lab frame (`RosterLab::frame` JSON drawn as boxes with PIL) are in `context/b1150/`: `cmp_874.png` (before over after), `after_1024s.png`, and `before_test.txt`.
- Phone landscape: button about 28 units (about 35 pt) drawn, 44 pt tap. Tablet: full 44 pt button in a taller footer, with the faces above it.
- Trade-off: on a phone on its side, the scrolled slim-strip card with Confirm showing fits 2 whole rows of faces plus a peek of a third. Before, it fitted 3. `touch_band_tests` `a_scrolled_card_shows_the_slim_strip` was relaxed to match: the grid grows (at least as many lines) and its foot is no lower.

## Not verified / not 1:1
- Not tried on a real phone or in the browser lab page. The pictures are from the lab's frame data drawn as plain boxes, with no real fonts or art.
- The menu is ours to design (PLAN.md), so nothing is compared with the original.
- On a phone on its side the drawn button is 28 units (about 35 pt), not the full 44 pt. The card has no more room there without covering the stats. Its tap is the full 44 pt.
