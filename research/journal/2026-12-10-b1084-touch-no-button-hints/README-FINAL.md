# B1084: touch builds show no PS2 button hints

Task: when touch controls are in use, turn off the match's button hints and the menus' PS2 glyphs.
A controller on the phone brings them back, because the hints follow the last input device.

Branch task/B1084. Screenshots are in `context/b1084/` (scratch, not committed). The journal refers to them by path only.

## Repro

Base build, run with `HST_TOUCH=1 HST_MENU=roster1`, `roster2` and `display`, at 1280×720.
Shots are in `context/b1084/before/`.

- The touch seat's roster card drew key caps: "N Rename", "Esc Leave", "L1 Costume 1 R1". A Select cap sat on the hand pill, and an L3 cap on the Singles pill.
- Settings > Display listed Key Hints and Button Icons.
- New test `roster/touch_caps_tests.rs` `the_touch_seat_shows_no_keys` fails on the base code: 8 caps drawn on touch at 19.5:9. Output is in `context/b1084/before/roster_test.txt`.

## Fix

- `hst-play` `legend.rs`: `touch_now()` is true when the last device was the touch screen, unless `HST_LEGEND` forces a style. `by_touch(Option<&Last>)` treats a missing `Last` resource as a touch build.
- The camera hint and the replay prompt chips follow the last device. Before, they were off on every touch build (B1096). Now a controller used on the phone brings them back, and touch hides them again.
- The keyboard key bar (`key_hints`) stays off on touch builds, as B1096 left it. A phone has no keyboard.
- Menus: `look.rs` glyphs, caps and tabs that show L1-R1 draw nothing while touch is the last device.
- The roster's keyboard seat (the touch screen on a touch build, `title_bar::taps_only()`) drops its Esc, N, L1, R1, Select and L3 caps. Taps still work.
- Settings > Display on touch builds never lists Key Hints.
- Button Icons is hidden while touch is the last device. It comes back when a controller was used last.
- Loading hints: on touch, the disc tips that name PS2 buttons are never picked. These are tips 1, 2, 7, 11, 12, 20, 26, and tip 32 (the umpire-select and announcer tip), as listed in `BUTTON_HINTS` in `loading.rs`. The other tips rotate as before.

## Tests

- `tools/check.sh -p hst`: 965 passed.
- `tools/check.sh -p hst-play`: 480 passed.
- New tests:
  - `legend` `match_hints_follow_the_last_device`
  - options `display_rows` asserts
  - loading `no_button_hints_on_touch`
  - roster `the_touch_seat_shows_no_keys`

## After

Shots are in `context/b1084/after/`.

- `roster1.png`, `roster2.png`: the touch seat shows no caps. The controller seat (2P) keeps LB, RB, Select, Menu and B.
- `display.png`: 6 rows, with no Key Hints and no Button Icons.
- `display-desktop.png`: the desktop build is unchanged.
- `match10.png`, `match20.png`, `match30.png`: a `HST_TOUCH=1` match with no PS2 chips. Only the touch pad's own buttons show.

## Not verified / not 1:1

- "A controller on the phone brings hints back" is proven by unit tests only. `--shot` runs read no pad, so no capture with a pad was possible.
- Not tried on a real phone or in a browser.
- These screens were not each checked on touch: `frame.rs`, the online lobby, the splash, Settings > Controls icons, `names.rs` keyed words with an explicit style, and the mods grid. Some of them draw glyphs with their own style.
- On a desktop with a touchscreen, a tap also hides last-device glyph art in menus. It comes back after a key or pad is used. This follows the last device by design.
- The loading-tip list was picked by eye from the 38 disc tips.

## State

Done.
