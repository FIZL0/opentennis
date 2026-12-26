# F154a: slimmer player card headers, with play style and skill tier on the portrait

## Report

The character select's player cards had a tall header. It took 50 px and had two lines. The character's name was in it.

F154a makes the header one line and 36 px tall. It also moves the play style and the skill tier onto the character's picture, as a strip along the portrait's foot.

This covers the picking cards and the locked-in and online compact cards. The approved concept is K97. The person's note on K35 says the play style must sit with the tier on the portrait, not beside the name.

## Choice

Why the header is slimmer:

- The name of the character is no longer in the header. The portrait and the strip show the character's kind of play.
- One line is easier to fit on small screens. The select now fits an iPhone 15 Pro Max at Auto's own menu size.

What the header holds now, left to right:

- The seat number, or the player's own name.
- The device, or the computer level.
- The pills.

When the pills and the words do not both fit, the pills give way in steps. The words stay whole. At 4:3 with four players, the Rename pill disappears. Its key still works, and the legend at the bottom lists it.

What the strip holds (`roster/tier.rs`):

- A play style band and a tier band. Both sit flush with the foot of the portrait.
- On a narrow portrait the two bands stack. On a wide portrait they sit side by side.
- The figure is drawn smaller, above the strip.
- The tier colours come from `challenge::grade_of`. Beginner is green. Intermediate is amber. Expert is crimson.
- Mod characters show the play style only.
- Random shows nothing.

The Controllers page uses the same header drawing. It keeps its own two-line 50 px header.

Touch:

- The costume arrows on the portrait moved up by the height of the strip. F154c reworks them.
- The touch sticky strip has no portrait. It still shows the play style beside the name. F154c changes that.

## Code

- `crates/hst/src/play/main_menu/roster/tier.rs`: the strip. It holds `strip_of`, `height` and `draw`, and uses `challenge::grade_of`.
- `crates/hst/src/play/main_menu/roster/band.rs`: the seat header, now drawn by a shared `seat_band`. The Controllers page calls the same drawing.
- `crates/hst/src/play/main_menu/roster/card.rs`, `roster.rs`, `touch_band.rs`: the card layout, the portrait arrows and the touch strip.
- `crates/hst/src/play/main_menu/tests/look_settings.rs`: `online_page_takes_the_selects_size_on_iphones`. This test used to require the select to shrink on every phone. It now requires it on at least one phone. The rule that Online uses the select's size is unchanged.

## Reproduction (tests)

- `roster/tier_tests.rs`, including `the_tier_is_the_disc_characters_grade`. It checks the strip's words and the tier colours.
- `roster/header_tests.rs`. It checks the one-line header and the pill steps.
- `online_page_takes_the_selects_size_on_iphones` in `tests/look_settings.rs`, as described above.

Results:

- `tools/check.sh -p hst roster`: TESTS PASSED, 68 tests.
- `tools/check.sh -p hst main_menu`: TESTS PASSED, 960 tests.

## Looked at by eye

Screenshots are in `context/f154a/run1/` (scratch, not committed). Checked:

- 4 players, 16:9, with keyboard and pads.
- 4 players, 4:3.
- The online lobby, including a remote player's mod character.
- A locked-in card with computer players.
- A mod character.
- A phone-sized touch window.

## Not verified / not 1:1

- The touch shot had the list scrolled. So the human's own touch card, with the costume arrows moved up, was checked by tests only. It was not checked by eye.
- Not run on a real phone.
- The menus are our own design. The original game has no such select to match 1:1.

## Review

A fresh reviewer read the diff against the task. Fixed: the header tests now also cover computer-level lines and the
online device icons. Noted on F154c: the scrolled touch bar still says the play style beside the name. Kept: a remote
player's mod that this machine lacks shows its donor character's play style, as its stats do.
