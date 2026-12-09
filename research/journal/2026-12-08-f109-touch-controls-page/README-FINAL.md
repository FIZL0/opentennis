# F109: Settings Touch Controls page

On a touch device, Settings gets its own Touch Controls page as a top tab. It holds Touch Layout, Fixed Stick, Edit
Touch Layout and Vibration, which moved out of Gameplay. Without a touch pad on, the tab is hidden.

## What changed

- `crates/hst/src/play/main_menu.rs`: new settings screen `Screen::TouchControls`. It sits before `Gameplay` in the
  enum, so the `Display..=Gameplay` settings range in `slide.rs` includes it.
- `crates/hst/src/play/main_menu/options.rs`:
  - `TABS` grows to 7, with "Touch Controls" last. `tabs_shown()` is `tabs_on(touch_page())`, a prefix of `TABS`, so
    pointer taps still index `TABS` by position.
  - Page rows `TOUCH` are Touch Layout, Fixed Stick, Edit Touch Layout and Vibration. In the browser only Vibration
    shows. `touch_rows(bool)` returns no rows without touch.
  - The four Gameplay row lists lost the touch rows. Save Bug Report is now last.
  - Page colour band `0xc84a9a` (pink-magenta). This is our choice.
- `crates/hst/src/play/setup.rs`: `HST_MENU=touch` opens the page.
- Screen added to the match arms in `menu_impl`, `over`, `legend`, `takeover` and `main_menu.rs`.

## Tests

- New `touch_controls_page` in `options.rs`.
- `save_bug_report_row` updated for its new position.
- `home_tests` `settings_pills_clear_the_name`: the floor drops from 100 to 90. Seven pills on a 9:19.5 phone portrait
  get three across at 96 wide, so the old floor could not hold.

## Shots

Taken at 390x844 with `HST_TOUCH=1`:

- `context/f109/touch.png`: the tab bar with all 7 tabs in one row, and the 4 touch rows.
- `context/f109/gameplay.png`: Gameplay without the touch rows.

Edit Touch Layout shows "In match" locked when opened from the main menu, as before.

## Not verified / not 1:1

The front-end is ours to design; there is no original to match, so no pixel or frame proof applies.

The home screen's Settings card with 7 pills was not shot. `HST_KEYS Escape` under `--shot` did not produce that frame.
It is covered only by the geometry test above.
