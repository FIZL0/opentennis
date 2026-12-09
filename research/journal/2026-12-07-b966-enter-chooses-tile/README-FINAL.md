# B966 — Keyboard Enter on the main menu chooses the highlighted tile

User request, 2026-12-07. This reverses B842's Enter = Start on the main menu.

## Reproduced

Yes. A new test, `enter_chooses_tile` (`crates/hst/src/play/main_menu/start_settings.rs`), feeds Enter, NumpadEnter,
Space, J and N through the main menu's keyboard reading (new helper `main_menu_keys`; `step_sys.rs` now calls it
instead of inline code) and steps the menu.

On the old `START_KEYS` (N, Enter, NumpadEnter) it failed: Enter was read as Start (`name: true, ok: false`), so it
opened Settings.

## Changes

- `START_KEYS` is now just N.
- Module doc and the `step_sys` comment updated.
- Main menu legend: the Start action (keyboard "N") now shows Settings. The pad Start glyph is unchanged.
- Choose, Quit and Update are all on ✕, which now shows "Enter, J" (it showed only J before, because Enter was Start).
- `start_settings_every_row` asserts Enter and NumpadEnter are not in `START_KEYS`.
- `legend_and_donate_name` follows the new legend action.

## Result

Enter, NumpadEnter, Space and J open the highlighted tile (Gauntlet). N opens Settings.

## Tests

`tools/check.sh -p hst` with the filters `start_settings` (5), `legend` (10) and `main_menu` (739): all pass.

## Not verified / not 1:1

- The main menu is ours, not from the original game, so there is nothing to compare against the original.
- Not tried live in the running game; covered by the unit tests only.
