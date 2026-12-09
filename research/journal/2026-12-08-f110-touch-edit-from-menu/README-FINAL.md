# F110: Edit Touch Layout from the menus

Settings > Touch Controls > Edit Touch Layout now works outside a match too. It opens over the menu's backdrop, and
Back closes it and undoes unsaved moves.

## What changed

- Edit Touch Layout is locked only while the on-screen pad is hidden (a controller took its place). Then its value
  reads "Off". The old "In match" value and the locked help text ("open it from the pause menu") are gone. The help
  now says Done saves, Back leaves them as they were.
- Outside a match the editor draws over the Settings wallpaper, and the button legend strip is cleared while editing.
  Stick and buttons use the same −/+/Reset/Done bar and drag as in a match. Done saves through the existing settings
  path, and the menu stays on the Touch Controls page.
- Back (Esc/Backspace, a controller's ○, Android's back key as BrowserBack) closes the editor in or out of a match. The
  touch pad then restores the layout it had when the editor opened.
- `touch_pad`'s `menu_form` used to close the editor whenever no match ran. It now closes it only when a match ends
  under it.
- `HST_PAUSE_SETTINGS=touch` opens the pause's Settings on Touch Controls, for shots.

Files:

- `crates/hst/src/play/main_menu/options.rs`: `touch_edit_locked`, `page_layout` early return, value and help text.
- `crates/hst-play/src/play/touch_pad.rs`: `menu_form`.
- `crates/hst/src/play/main_menu/step_sys.rs`: Back closes the editor.
- `crates/hst/src/play/main_menu/legend.rs`: legend empty while editing.
- `crates/hst/src/play/main_menu/pause.rs`: `HST_PAUSE_SETTINGS=touch`.

## Tests

- `options.rs` `touch_edit_opens_outside_a_match`: not locked with the pad shown and no match; locked without the pad;
  help text does not mention the pause.
- `touch_pad.rs` `editing_stays_open_outside_a_match_and_shuts_as_one_ends`.
- `tools/check.sh -p hst main_menu`: 793 passed. `-p hst-play touch_pad`: 17 passed.

## Shots

In `context/f110/`, taken with `HST_TOUCH=1`:

- 390x844 from `HST_MENU=touch`:
  - `page.png`: the Edit row reads Edit.
  - `editor.png`: backdrop, bar at the top, stick and buttons, yellow box on the buttons, no legend.
  - `back.png`: Escape returns to the Touch Controls page with Edit Touch Layout selected.
- 844x390 with `--play HST_PAUSE=8 HST_PAUSE_SETTINGS=touch`: `pause_editor.png`, the editor over the match court from
  the pause, as before.

## Decisions

- The backdrop is the Settings wallpaper, not a still court view, because the menus have no court rendered.
- Back is keys only. The overlay takes every touch, so a touch-only iPhone has no Back in the editor. Done, or Reset
  then Done, are its ways out, same as in a match before this task.

## Not verified / not 1:1

The front-end is ours to design; there is no original to match.

No real phone run. The shots are desktop with `HST_TOUCH=1`. Android's back key mapping to BrowserBack is assumed from
the existing start page code and was not tried on a device.

Dragging and sizing outside a match were not driven by touch in a shot (no scripted touches). It is the same code path
as in a match.
