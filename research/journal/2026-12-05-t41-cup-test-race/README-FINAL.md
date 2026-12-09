# T41: cup test race

Test: `play::main_menu::tests::tour_teams::the_cup_sizes_itself_with_byes_and_no_computers`.
It failed under load in C52a's merge gate and passed when run alone.

## Cause

The menu's saved-cup text (the copy the Continue line and the Tournament screen read) was one
process-wide value. The cup test opens Tournament with no cup, which loads the saved one if it
isn't finished.

Another test in the same binary, `quit_without_saving_removes_the_saved_cup`
(`crates/hst/src/play/main_menu/tour.rs`), saves an unfinished cup into that value mid-run. When
the two ran at the same time, the cup test got Standings instead of Who's playing?, and its
Draw/Start presses did something else.

Nothing to do with wall-clock time, ports or other processes.

## Reproduction

Running just those two tests with `--test-threads=2`: 38 of 40 runs failed before the fix, and
0 of 40 after.

## Fix

`crates/hst/src/play/main_menu/tour.rs`: every read and write of that value goes through one
helper. The shipped game keeps the process-wide value. Test builds keep one per test thread (each
Rust test runs on its own thread), so tests can't see each other's saved cup. No timeout changed.

## Check

`tools/check.sh -p hst main_menu`: 704 tests passed.

## Left alone

The on-disk save file (`saves/tournament.cup`) is still shared by tests in one process. Only
`quit_without_saving_removes_the_saved_cup` writes it directly, so no race has been seen there.

## Not verified / not 1:1

None. Test-only change; no gameplay, nothing to compare with the original.
