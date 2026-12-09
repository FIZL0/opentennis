# F82: Mode menu tidied

Build option C, approved on concept K19 (How the Mode menu looks): today's online lobby Mode menu, tidied.

## What changed

Code: `crates/hst/src/play/main_menu/online/mode_menu.rs`

- Every pill is one size: 22 high, 400 wide in menu units, three shared columns, left-aligned, 8 gap.
- Group headings Match, Tournament and Team sit left-aligned above their row.
- Title "Mode" is centred.
- The note "The dot is the mode now. Everyone stays in the lobby." stays at the bottom.
- Pill words are drawn at one size for every pill (12 at most). They shrink together only if the longest choice (Daily challenge) would not fit whole beside the dot, so no pill's words are squeezed.
- The dot marks the lobby's current mode. It sits in the left padding of the pill, which the words never enter.
- The Cancel choice is removed from the menu and from the `Choice` enum. ○ or a press off the box closes it. The button bar already shows "○ Cancel" over the lobby and over the host's Who's playing?.
- Down from Team up wraps to Match on the nearest column.

`draw.rs` needed no change.

## Tests

`crates/hst/src/play/main_menu/online/mode_menu_tests.rs`:

- Updated for the removed Cancel choice.
- New `circle_cancels`.
- New `pills_are_equal_and_words_whole`: one size, shared columns, glyphs on pills not squeezed.

`tools/check.sh -p hst online`: 179 passed.

Checked by eye with `HST_MENU=lobby-mode tools/shot.sh`. The screenshot is in `context/f82/` (not in git).

## Not verified / not 1:1

- The front-end is ours to design (PLAN.md), so there is no original to match.
- The concept page's exact pixel sizes were not readable (the artifact page needs a login). Sizes were chosen to match its description: smaller equal pills, left headings, Daily challenge fits.
