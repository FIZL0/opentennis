# B832a — Gauntlet and tournament: Back says Quit, Gauntlet asks first

## What changed

- The Back legend on the gauntlet Ladder and the tournament Standings (both the normal and the "computer match being played out" variant) now says "Quit" instead of "Save & quit".
- Back on the gauntlet Ladder (local runs; online team-up runs keep their own Lobby / Give up) opens a "Quit the run?" pop-up with three choices:
  - Save and Quit: goes home, the run is kept, and the Gauntlet reopens on its Ladder. Note: "Keep this run to continue later".
  - Quit without Saving: the run ends and is removed from the save. The main menu Gauntlet card no longer shows a run under way, and the best run is left unchanged. Note: "End this run and delete its save".
  - Cancel / Back: stays on the Ladder. Note: "Back to the ladder".
- Legend while the pop-up is up: Move / Choose / Cancel. Mouse and touch pick its rows too.
- The tournament's pop-up drawing is now shareable (title and notes passed in), so both use the same look.
- Code: `crates/hst/src/play/main_menu/gauntlet/quit.rs` (new); tests in `gauntlet/tests_quit.rs` (legend labels; quit without saving drops the run from what the save writes; Save and Quit keeps it; Cancel stays).

## Not verified / not 1:1

- Menus are ours, not 1:1 with the original, so no comparison against the original game was needed.
- The pop-up over the Gauntlet Ladder was not screenshotted. There is no sample screen for it; adding one means editing the shared sample-screen list in `setup.rs`, which is outside this task's files. It uses the same drawing as the tournament's pop-up, which was checked when that pop-up landed.
- The save test checks what the save would write (the run gone) rather than the file on disk, because the kept save text is shared by every Gauntlet test running in parallel.
- Quit without Saving does not count the abandoned run toward the best run (Give up on the Ladder still does). This is a choice, not from the brief.
