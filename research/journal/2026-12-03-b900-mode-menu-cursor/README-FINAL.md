# B900: online lobby mode menu opens on the current mode

Task: the Team up popup (opened by △ in the lobby, a tap on the mode pill, or □ on the online character select)
should open on the lobby's current mode. While it is open, the header mode button (e.g. "Tournament") must not
change, and it changes only when a mode is confirmed. Cancel leaves it as it was.

## What changed
- `crates/hst/src/play/main_menu/online/team.rs`: the menu opens on the row of the lobby's own mode (Gauntlet,
  Challenge, Daily challenge, Tournament, or Singles). Before, it opened on row 0 (Gauntlet) for every team-up
  lobby, and on the Singles row in a Tournament lobby.
- Header: the mode button's word is drawn from the room's mode only, and the menu sends nothing until a row is
  chosen. No code path was found that changes the word while the menu is open. Lobby taps under the popup are
  masked, and moving in the menu only moves the menu's own cursor.
- New test `popup_focus.rs`, `mode_menu_opens_on_the_mode_and_changes_nothing_until_chosen`: opens the menu all
  three ways in Tournament, Gauntlet and Challenge lobbies, presses every other button, and checks that nothing is
  sent and the word stays. It also checks that Cancel changes nothing. Choosing another row is the change.
- Behaviour change: from a Tournament lobby, ✕ straight away used to go back to Singles (F42's round-the-cycle).
  Now the cursor starts on Tournament, and Singles is one row down. Existing tests were updated for that.
- Tests: `tools/check.sh -p hst main_menu::online`, all pass.

## Not verified / not 1:1
- Not run live in the game. Only unit tests cover this.
- The header change the report describes was not reproduced. If it came from a room update arriving over the
  network while the menu was open, or from something outside the menu code, it is not covered here.
- The original game has no online mode, so nothing here is 1:1. The front-end design is ours.

## Spec review

Fixed: the mode pill's doc comment still described the old Singles-row opening; the test's "✕ on the current mode's row
changes nothing" claim is now actually pressed (on Challenge). Noted, not changed: the brief's "Square" is △ in the lobby
since B880 (□ there is Remove/Kick, which opens Kick on a guest's card and never the mode menu); □ still opens the mode
menu on the character select. Opening the menu from the select switches the screen behind it to the lobby (as F42
made it); that may be what looked like the header changing, and is not changed here.
