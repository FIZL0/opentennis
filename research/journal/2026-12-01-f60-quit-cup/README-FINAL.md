# F60: Tournament: quit the cup in progress

## What changed

- Tournament Standings page: Back (legend "Save & quit") no longer leaves at once. It opens a "Quit the cup?"
  pop-up, also while a computer match is being played out unseen. The countdown to the next match waits while it is up and starts again on Cancel.
- Choices, as in the in-match quit confirm:
  - "Save and Quit": keeps the cup. It is saved after every match, so Continue still lists it (the old behaviour).
  - "Quit without Saving": ends the cup. The menu's cup is cleared and its save file deleted, so Continue and the
    home Tournament line no longer list it.
  - "Cancel" (or Back): returns to the Standings.
- A note under the pills says what the chosen one does. Up/down (or left/right) move, wrapping. A pointer tap on a
  pill chooses it; a tap outside cancels.
- Drawn in `tour_screen.rs`, laid out like the in-match quit dialog in `menu.rs`: 320-wide box, 288×32 pills 40 apart
  under the title, the pause dialog's colours (PANEL/CHOSEN/UNCHOSEN), the note under them. Centred on the view, so it
  works at any aspect ratio.
- Online cups unchanged (they have their own Back handling).
- `HST_MENU=tour-quit` shoots the pop-up (on "Quit without Saving").

## Checks

- Test `quit_without_saving_removes_the_saved_cup` in `crates/hst/src/play/main_menu/tour.rs`: Cancel keeps the
  pop-up away, Save and Quit keeps the saved cup, Quit without Saving deletes it from disk and from the Continue list.
- `tab_shows_the_standings_table` updated for the pop-up.
- Shots at 16:9 (1280×720) and 4:3 (960×720): `context/f60/quit-169.png` and `context/f60/quit-43.png` (not in git).
  Both lay out centred and uncropped.

## Files

- `crates/hst/src/play/main_menu/tour.rs`, `tour_screen.rs`, `setup.rs` (the shot's screen name).
- `pause.rs`, `confirm.rs` and `save_game.rs` needed no change: the existing `save_game::cup::clear` runs via the
  TourSave effect with no cup.

## Not verified / not 1:1

- The pop-up is the front end's own drawing of the in-match quit dialog's layout and words, not the same textures or
  code. `menu.rs` draws the pause dialog from the match's own art, which the menu does not load. The front end does not
  have to match the original (PLAN.md), and the original game has no tournament-quit pop-up to compare with.
- Not tried by hand with a controller or touch. Covered by the unit test and the shots.
