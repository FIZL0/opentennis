# B1102: touch menus' key art

Task: on touch, the menu pills and the bottom legend still showed key art. The art was Rename's N, Leave's Esc,
Controllers' Options and Start, the Add COM triangle, the select's L3 Singles and Doubles, and the legend bar's ✕, ○,
L2 and R2. The menus should work by taps alone, with the taps kept and the art dropped.

Branch task/B1102. Shots are in `context/b1102/before/` (scratch, not committed). The journal refers to them by path only.

## Repro

Not reproduced. The branch base (merge 1c8a1414) already holds B1084: touch builds show no PS2 button hints. That
hides all the `look.rs` key art (pills, glyphs, L1/R1 tab caps) while the touch screen is the device last used. The
roster seat's caps are hidden by `title_bar::taps_only`. The task was most likely filed before B1084 landed.

Shots with `HST_TOUCH=1` and `HST_MENU=roster1`, `chars` and `assign` via `tools/shot.sh`, at 1560×720 (19.5:9) and
960×720 (4:3). They are in `context/b1102/before/`. No key art shows on any pill: Rename, Leave, Costume,
Right-handed, Singles/Doubles, Controllers' Start or Add COM. No legend bar is drawn on touch.

## Fix

- Decision: the art keeps following the device last used (B1084's `legend::touch_now`). It does not follow
  `taps_only`. `taps_only` is true for the whole run of a phone build, even with a controller attached. B1084 made a
  controller bring the art back on purpose, so `taps_only` would undo that.
- `crates/hst/src/play/main_menu/look.rs`: a private `touch()` helper wraps `legend::touch_now()`. A test-only
  per-thread override, `with_touch`, lets the tests set the state. The real flag is a process-wide atomic in
  `hst-play`, so the tests could not set it directly.
- New test `crates/hst/src/play/main_menu/touch_art_tests.rs`, `touch_menus_draw_no_button_art`. It covers roster1,
  chars (doubles) and assign at 19.5:9 and 4:3. Off touch, the menus draw button art. On touch, they draw none.
  With the touch check disabled (as before B1084), it fails with "assign at 2.1666667: button art on touch". With the
  check in place, it passes.

## Tests

- `tools/check.sh -p hst main_menu`: 877 passed.

## Not verified / not 1:1

- Not tried on a real phone or in a browser.
- The legend bar with a controller used last on a phone was not captured. `--shot` runs read no pad.
- The menus are ours to design, so there is nothing to match against the original.

## State

Done. Reproduced: no. It needs the person to confirm on a phone.
