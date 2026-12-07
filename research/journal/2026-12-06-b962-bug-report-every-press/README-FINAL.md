# B962 Save Bug Report on every press

## Bug

- Settings > Save Bug Report stamped its file name to the second (`bug-report-YYYYMMDD-HHMMSS.zip`). A second press in the same second overwrote the first report, and the row and note looked the same ("Saved", same name): no new zip, no message.
- Every press also ran the folder opener (`xdg-open`), which raised the file manager over the game.

## Reproduced

- Yes. New test `hst-base` `bug_record::tests::reports_in_a_row_are_each_kept` on main's `report.rs` failed: "assertion left != right failed: the second report overwrote the first", both paths `.../bug-reports/bug-report-20261206-214840.zip`.
- After the fix it passes. The new `hst` options test `bug_reports_in_a_row` (two presses each write a report, note changes, row shows "Saved (2)") passes too.

## Fix

- `report.rs` creates the file with `create_new` and adds `-2`, `-3`, ... on a clash, keeping earlier files.
- `options.rs` counts saves this launch (row value "Saved", then "Saved (N)"). It opens the report folder only the first time per launch per folder; the note then says "its folder opened with the first one".
- The existing `save_bug_report_row` test and the new one share a lock, since they share statics.

## Build note

- Test builds got killed by systemd-oomd while the user's games used about 12 GB. Running `check.sh` under `systemd-run --user --scope -p ManagedOOMMemoryPressure=auto` with `CARGO_BUILD_JOBS=1-2` got through.

## Not verified / not 1:1

- Not checked by hand on desktop that the game keeps focus. Not tried: this was an unattended run, and launching the game for checks is the user's call.
- The first press still opens the folder with `xdg-open`, which can take focus as before. Opening a window without raising it isn't reliably possible across desktops and Wayland, so the fix is to not open it again.
- If the player closes that window, later presses that launch don't reopen it.
- Menus aren't held to the original (no 1:1 needed).
