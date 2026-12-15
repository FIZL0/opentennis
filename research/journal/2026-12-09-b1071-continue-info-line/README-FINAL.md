# B1071 Continue's info line moves to the bottom info bar

## Problem

The Continue screen's line ("Last match · 5 saved · newest first · keeps 5", or "3 saved · newest first · keeps 5") was drawn under the title tab, top left. The other menu screens put their hint or description line in the dark bottom info bar. The Mode menu's "Choose between singles and doubles..." line is one example, drawn by `Draw::info` in its bar at 404..436 of the 448-unit screen.

Before shots:

- `context/b1072/before/continue-screen-ps.png` (line under the tab)
- `context/b1072/before/mode-ps.png` (Mode's hint in the bottom bar)

## Change

- `crates/hst/src/play/main_menu/continue_screen.rs`, `layout`: the line is now drawn with `d.info(...)`, in the same bar, position, size and style as the Mode menu.
- The navy foot bar and Resume now end 4 units above the info bar's top (`INFO_TOP - view top - 4`), as the Find a lobby page does since B977. The cards have less room, so they shrink to fit above it.

## Test

- `count_line_is_the_info_line` (in `continue_screen.rs` tests): at six aspects, from 9:19.5 up to 32:9, the line is the info line's text, and every card and Resume tap area ends above the info bar. It fails on the old code, which has no info line.
- `cards_fit_each_aspect` still passes.
- `tools/check.sh -p hst continue`: 25 passed.

## After

Shots in `context/b1071/after/`:

- `continue-1280x720.png`
- `continue-960x720.png` (4:3)
- `continue-600x900.png` (portrait)
- `continue-rematch.png`

The line sits in the bottom bar at each size, and nothing overlaps.

## Not verified

- The menus are ours by design, not 1:1 with the original. No proof beyond the shots and the layout test.
