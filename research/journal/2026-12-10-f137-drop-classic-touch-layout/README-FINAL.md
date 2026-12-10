# F137: drop the Classic touch layout

User decision, 2026-12-10: the Classic on-screen touch pad layout (the diamond of face buttons) is removed. Standard
(the curve) is now the only layout, with no setting.

## What changed

- Settings > Touch Controls: the "Touch Layout" row is gone (its label, help text, Standard/Classic words, toggle and
  value).
- The settings field for the layout is removed, along with the pad's Classic flag and the layout's diamond branch.
- The classic loops in the touch pad's layout tests are removed. The browser-layout test now checks the Standard
  layout's general rules: all keys on screen, no overlaps, shoulders above the stick zone, menu stick circle inside.
- An old `touch_layout = classic` line in settings.txt is read and ignored (it loads as Standard). No `touch_layout`
  line is written any more.
- New test `touch_layout_classic_line_is_ignored` in `options.rs` checks that.

Not in scope: the browser pad (`web/touch.js`) is untouched.

## Tests

- `tools/check.sh -p hst touch_`: 18 passed.
- `tools/check.sh -p hst-play touch_pad`: 27 passed.
- `cargo build -p hst`: warning-free.

## Not verified / not 1:1

none (menu and touch UI is ours, not the original's; not checked on a real phone in this task).
