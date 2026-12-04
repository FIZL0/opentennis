# B905: the match debug report names the menu mode

The match debug report (B850b) now has a `Started from:` line under `Started:`. The menus set it as they start a
match, through `debug_report::started_from`, the same kind of hand-off as the menu hand's report:

- Local starts (`step_sys` Launch): `Continue (a saved match resumed)`, `Daily`, `Challenge`, `Gauntlet`,
  `Tournament`, or `Match`. The checks run in that order (`main_menu/report_mode.rs`), asked before
  `continue_screen::started` clears the resume.
- Online lobby starts (`online::launch`): `Online lobby`, with `(Tournament)`, `(Gauntlet team-up)` or
  `(Challenge team-up)` added from the room.

The value stays set for the matches after it, so a rematch from the end screen keeps its mode. A match that no menu
started (command-line `--play`) reads "not reported".

The brief listed `play/menu.rs` (the pause menu), but no match starts from there. The real start points are
`main_menu/step_sys.rs` and `main_menu/online.rs`, so those got the one-line calls.

## Not verified / not 1:1

- Not run in a live game. Covered by unit tests for the line and the mode names, and by cargo check. The report is
  our own debugging aid with nothing in the original to match.
- Next Match from the end screen (a Gauntlet, Challenge or Daily next tier) keeps the last mode the menu set. That is
  right as long as it goes through the menu's Launch again or stays in the same mode. I didn't trace every path.
