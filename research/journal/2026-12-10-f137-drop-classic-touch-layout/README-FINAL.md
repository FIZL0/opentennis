# F137 — Drop the Classic touch layout (user decision 2026-12-10)

## What changed

Standard is now the only on-screen pad layout: the curve of face buttons under the right thumb, Pause and Camera top left, emotes top right. Classic is gone.

Removed:

- The Touch Layout row in Settings > Touch Controls (its label, help text, Standard/Classic choices, toggle and value).
- The `touch_classic` setting.
- The `touch_pad::CLASSIC` flag and the diamond branch in `Layout::of`. `Layout::of` no longer takes a classic flag.
- The classic loops in the tests.

Touch Controls now lists Fixed Stick, Edit Touch Layout and Vibration. The browser build shows Vibration only.

Settings files: an old `touch_layout = classic` (or `standard`) line is read and ignored, and the game loads Standard. No `touch_layout` line is written any more.

The browser pad (`web/touch.js`) is untouched; it is not part of this task.

## Tests

- `touch_pad` layout tests run on the one layout.
- `layout_follows_the_browser` now checks the pad unit, that every button sits inside the window on a spot of its own, and that the shoulders sit above the stick zone. Its diamond-position checks went with the diamond.
- New `options.rs` test `an_old_touch_layout_line_is_read_and_left_out`.
- `tools/check.sh -p hst-play touch_pad`: 22 passed.
- `tools/check.sh -p hst touch`: 14 passed.

## Not verified / not 1:1

- Not looked at on a phone or tablet. The Touch Controls page shows only on a touch screen; its rows are checked by the `touch_controls_page` test.
- A player's saved Edit Touch Layout moves made on Classic now apply to Standard's curve. The moves are offsets that the layout keeps on screen, and nothing converts them.
- The front-end is ours (PLAN.md), so there is nothing in the original to compare against.
