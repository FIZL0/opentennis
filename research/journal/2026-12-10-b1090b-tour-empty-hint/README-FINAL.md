# B1090b Tournament setup at Menu Size 150%: empty-list hint over a row, dropdown over the count

## Reported

Photo: `context/notes/uploads/20261210-104850-image.png`.

At Menu Size 150% the "Who's playing?" page lays out narrow: one list holding the people lines, the rules and Draw. The empty-list hint "Add a name for everyone playing." was placed under the last *people* line only. In the narrow single list it was drawn over the rule row after "+ Add name" (Matches), or over the count line at the foot of the page. The open rule dropdown could reach the bottom of the page and cover the count line ("0 players · ...").

## Reproduced (before)

- `tools/shot.sh` with `settings.txt` `menu_size = 150`, 1920x1080, `HST_MENU=tour-empty`: the hint is drawn over "0 players · 2-player cup · 2 byes".
- `HST_MENU=tour-doubles-list`: the Courts dropdown opens down over the count line.
- Shots are in the session scratchpad, not committed.

## Fix

`crates/hst/src/play/main_menu/tour_screen.rs`:

- The hint goes under the last line of the list it belongs to. Wide: the people list. Narrow: the whole list, so after Draw.
- The hint is left out when that line is scrolled off, or when it would not fit above the page's bottom (narrow: above the count line).
- Row placement moved into its own function, `setup_rects`, shared by the page and a test helper, `setup_spots`.
- The open dropdown's reach (`drop_span`): narrow, it stops above the count line at the foot; wide, it stops under the count box at the panel's top.

## After

Same shots:

- The hint is left out at 150% 16:9, because the list scrolls and has no room for it. The count stays clear.
- The Courts dropdown opens upward over the rows above, and the count line shows.

## Test

`tests/tour_setup.rs`: `the_empty_lists_line_and_dropdowns_leave_the_rows_and_count`. It runs Menu Size 100% and 150%, at 16:9 and 4:3, with the cursor on each line. Checks:

- The hint never overlaps a row or the foot. It is drawn in all four layouts.
- The Courts dropdown's choices stay within the span that leaves the count in view.

Passes.

Reproduced: yes.

## Not verified / not 1:1

- The front-end is ours (PLAN.md), so there is nothing to compare against the original.
- Narrow at 150% the hint is usually left out, because the list scrolls past Draw. This is the brief's "drop it when it doesn't fit".
- The open dropdown can still cover the page's "Who's playing?" title when it opens upward. This was already so before this change; not asked.
