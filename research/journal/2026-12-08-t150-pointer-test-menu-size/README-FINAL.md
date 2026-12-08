# T150: pointer tests no longer miss their clicks when other tests change the menu size

`play::main_menu::clubhouse::tests_profile::profile_name_row_live_clicks` failed under load in B990's
merge gate and passed when run alone. This entry makes it, and its sibling
`profile_name_row_live_taps`, robust. No timeout was widened, and nothing gameplay or visual changed.

## What it raced

The menu pointer system (`crates/hst/src/play/main_menu/pointer/system.rs`, `pointer`) converts window
positions to menu units. It uses the Menu Size in `widescreen::MENU_SCALE` and the view rect from
`widescreen::view` (ASPECT, SAFE, MARGIN). All of these are process-wide statics.

Other tests run in parallel and write them:

- `auto_size_tests.rs` swaps `MENU_SCALE` to 0.5 for a moment.
- Every test app that runs the menus' `fit_grid`, and the pause menu's `fit`, stores its own Menu Size.

When one of those ran beside the test, the click was computed from hit rects in menu units (scale 1)
but mapped with the other test's scale. It landed off the name chip, so the pop-up never opened. The
assertion failed with "the chip's click opens the pop-up": left (Main, None).

This was not wall-clock time, ports or files. The test already used manual time steps and the
`MOUSE_TESTS` lock.

## Reproduction

Running the hst test binary's `main_menu` tests with `--test-threads 64` from `crates/hst`, plus 16
busy-loop CPU hogs, failed in 6 of 10 runs. The failures were `profile_name_row_live_clicks` and
`profile_name_row_live_taps`, with the same assertion. After the fix, 0 of 15 runs failed.

## What changed

- New resource `pointer::PinnedView(pub f32)` in `crates/hst/src/play/main_menu/pointer.rs`. When it is
  present, `pointer` measures against the whole window at that Menu Size and ignores the globals.
- The live game never inserts `PinnedView`, so its behaviour is unchanged.
- Both live tests in `clubhouse/tests_profile.rs` insert `PinnedView(1.0)` before they click or tap.

## Follow-up

The three mouse tests in `pointer/tests.rs` (`resting_mouse_keeps_the_pads_cursor` and two others that
drive `pointer` the same way) have the same exposure. They were filed as a new task rather than fixed
here, to keep this change in scope. The follow-up is T151 (`plan/TODO.md`, after T150).

## Not verified / not 1:1

None. This is test-only robustness. Nothing gameplay or visual changed.
