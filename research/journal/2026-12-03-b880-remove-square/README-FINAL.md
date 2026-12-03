# B880: Remove is □ on every screen (user 2026-12-03)

## What changed

- Online lobby, host:
  - □ removes a computer player (its card) and asks before kicking a guest.
  - △ opens Mode (Singles / Doubles / Tournament, with the Team up menu), from anywhere in the lobby.
  - Before: △ removed or kicked, □ was Mode / Swap team.
- Online lobby, guest: △ is Swap team.
- Gauntlet and Challenge lobbies: a held computer seat (3P / 4P) now refuses □. It used to refuse △.
- Mods → Installed → Texture packs (My packs):
  - □ is Remove (asks first).
  - Select is Move down. △ Move up is unchanged.
  - The ▼ chevron tap sends Select.
  - The chosen pack's panel third button is now "Remove" (□), not "Move down".

## Where the code is

- crates/hst/src/play/main_menu/online.rs: lobby step and press handling.
- crates/hst/src/play/main_menu/legend.rs: lobby legend (□ Remove / Kick, △ Mode / Swap team).
- crates/hst/src/play/main_menu/card_remove.rs: the card band's Remove / Kick hint now draws □.
- crates/hst/src/play/main_menu/online/arrange.rs: a tap on the Remove / Kick pill sends □.
- crates/hst/src/play/main_menu/online/lobby.rs and frame.rs: the mode pill draws △ and a tap on it sends △ in the lobby. frame.rs gets `bar_on` (the caller picks the button art and the tap); `bar` is unchanged for its other callers.
- On the online character select the mode / team pill stays □. □ / Tab still moves the mode or team there. This task did not change that.
- crates/hst/src/play/main_menu/mods_screen/packs.rs and grid.rs: texture-pack Remove / Move down.

## Tests

- New: crates/hst/src/play/main_menu/tests/remove_square.rs.
- Updated: the online tests (arrange.rs, open_tests.rs, popup_focus.rs, online.rs such as `a_guests_square_swaps_team`) and mods_screen.rs `texture_packs_list`.
- `tools/check.sh -p hst main_menu`: 585 passed.

## Checked by eye

- `--shot` with HST_MENU=lobby-bot: "Tab Remove" on the computer's card, "L" on the Doubles pill, "L Mode" in the legend. Keyboard: Tab = □, L = △.
- Screenshots are in context/b880/ (lobby-bot.png, lobby-bot-s.png, lobby-guest.png, lobby-guest-s.png), not in the journal.

## Not verified / not 1:1

- The menu and lobby layout is ours (PLAN: the front-end does not have to match the original), so there is nothing to check against the original.
- The mod pack panel was not screenshotted.
- A pad's glyphs were not screenshotted. Only the keyboard legend in the lobby shot was checked.
