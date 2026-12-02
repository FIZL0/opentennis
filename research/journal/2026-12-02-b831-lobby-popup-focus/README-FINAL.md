# B831: Lobby popups keep the lobby's focus

Moving the cursor in a popup over the online lobby also moved the lobby's focus behind it. Popups now use their own cursor.

## Cause

- The lobby's popups (Team up, Kick, Leave the lobby?, Download?, Keep the mods you downloaded?) drew and stepped with the lobby page's cursor (`Menu::sel`). ↑↓ or a pointer hover on a popup row moved the lobby's focus.
- Team up's Cancel from the lobby and the Keep prompt's answer also reset the lobby's focus to its first item.

## Fix

- All five popups use the popup cursor `net.ask_row`, the cursor the Download prompt already used over select/confirm (B484). The doc is updated.
- New `Menu::lobby_popup()` in `online.rs` says a lobby prompt or Team up is up. While one is, `pointer/point.rs` `choose` sends a hover or tap on a row to `ask_row`.
- The lobby's `sel` is left alone while a popup is up. Opening one from the character select (Leave, Team up) still puts the lobby's focus on its first item, as before.
- Kick and Leave still store and restore the lobby's cursor on close.

## Tests

- New `crates/hst/src/play/main_menu/online/popup_focus.rs`, `lobby_prompts_keep_the_lobby_focus`: for each of the five popups, open it with the focus on a guest's card, press ↓, hover the other row, close. The popup's row moves; the lobby's focus does not.
- `team.rs` `team_menu_from_chars_goes_back` now expects the lobby focus kept at 5 after Team up ○ from the lobby.
- `tools/check.sh -p hst`: 599 passed.

## Not verified / not 1:1

- Original: none. The online lobby is our own front-end, with no counterpart in the original game.
- Not checked by eye in a running build. Logic and unit tests only; the draw uses the same row index the test checks.
