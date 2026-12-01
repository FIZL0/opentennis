# B811: Main Menu back pill reads "Title Screen"

## What changed

- On the Main Menu (Clubhouse home), the top-left back pill read "< Main Menu", but this screen is the Main Menu and Back leads to the title screen. It now reads "< Title Screen".
- The pill grows to fit its words (words' width + 46 units for the arrow and room). It is never narrower than the layout's 150-unit box, so the label is not squeezed. The Back hit area follows the pill's width.
- The bottom key legend's Back label already says "Back", not "Main Menu", so it was left alone.
- `menu_main_step.rs` needed no change: its Back already goes to the title screen (splash).

## Files

- `crates/hst/src/play/main_menu/clubhouse/bar.rs`: const `TAB_WORDS` = "Title Screen"; pill width is `max(150, words + 46)`.
- `crates/hst/src/play/main_menu/clubhouse/tests.rs`: new test `back_tab_reads_title_screen_and_fits` (wide fake letters force the pill to grow; every letter is at full size and inside the pill; hit area is as wide as the pill).

## Checks

- `tools/check.sh -p hst clubhouse`: 6 pass.
- Shots of `HST_MENU=main` in `context/b811/run1/`, at 1280×720 (16:9), 960×720 (4:3) and 500×1000 (portrait). At all three the label fits the pill with room to spare and does not reach the pads/disc header on the right.

## Not verified / not 1:1

- Nothing to the original: the front-end is ours to design. The original's pill said "Main Menu".
