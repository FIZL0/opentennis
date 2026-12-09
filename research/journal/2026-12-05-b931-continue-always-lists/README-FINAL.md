# B931: Continue always opens the list of saved matches

## Task
The main menu's Continue tile must always open the Continue screen (the list of saved matches), whatever the
save count and whether Online is on or off.

## Report
With Online on, Continue dropped straight into a resumed match lobby ('Continue' lobby, 'Unfinished match 0-1 30-15')
instead of showing the list.

## Cause
`continue_chosen` in `crates/hst/src/play/main_menu/continue_screen.rs` resumed directly when there was exactly one
entry: one save, only a saved tournament, or only the last match played. An online save then hosted its lobby at once.
Online on/off made no difference; the count of 1 did.

## Reproduced
New test `continue_opens_the_list_first` in `crates/hst/src/play/main_menu/continue_list_tests.rs`. It presses ✕ on the
Continue tile with 1 and 3 saves, Online off and on. On main's code it failed with "1 saves, Solo: the Continue list,
not Lobby".

## Fix
Continue always opens the screen when there is anything to continue. Picking an entry there (✕) resumes as before:
- an online save hosts its lobby,
- a local save starts the match,
- a tournament opens Standings,
- the last match replays.

Decision: the change applies to every single-entry case, including a lone saved tournament or a lone last-match card,
because the brief says "whatever the save count".

Old tests that asserted the skip were updated: `continue_screen.rs`, `continue_rematch.rs`, `continue_cup.rs` and
`tests/setup_pickers.rs`.

## Tests
The whole `hst` crate passes: 734 tests, including `continue_opens_the_list_first`.

## Not verified / not 1:1
The main menu and front-end are ours to design, not taken from the original, so there is nothing to compare against the
original. Not checked live in the running game by eye; only the menu tests cover it.
