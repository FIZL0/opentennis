# B962 Save Bug Report on every press

## Bug

- Settings > Save Bug Report stamped its file name to the second (`bug-report-YYYYMMDD-HHMMSS.zip`). A second press in the same second overwrote the first report, and the row and note looked the same ("Saved", same name): no new zip, no message.
- Every press also ran the folder opener (`xdg-open`), which raised the file manager over the game.

## Reproduced

- Reported symptom ("a second press does nothing at all"): reproduced: no.
- Related defect, reproduced: two saves in the same second wrote one file. New test `hst-base` `bug_record::tests::reports_in_a_row_are_each_kept` on main's `report.rs` failed: "assertion left != right failed: the second report overwrote the first", both paths `.../bug-reports/bug-report-20261206-214840.zip`.
- After the fix it passes. The new `hst` options test `bug_reports_in_a_row` (two presses each write a report, note changes, row shows "Saved (2)") passes too.
- Likely cause of the reported symptom, from reading the code, not proven:
  - Menu clicks act on mouse-button down (the pointer system's `just_pressed` on Left).
  - The folder window opening then takes the pointer and focus.
  - Bevy 0.20 releases held keys when the window loses keyboard focus (`KeyboardFocusLost`) but not mouse buttons, so the left button can stay "held" in the game.
  - The next click then isn't a fresh press and does nothing.
  - Opening the folder only once per launch removes the trigger for later presses.
  - Follow-up filed to release mouse buttons when the game window loses focus: B964.

## Fix

- `report.rs` creates the file with `create_new` and adds `-2`, `-3`, ... on a clash, keeping earlier files.
- `options.rs` counts saves this launch (row value "Saved", then "Saved (N)"). It opens the report folder only the first time per launch per folder; the note then says "its folder opened with the first one".
- The existing `save_bug_report_row` test and the new one share a lock, since they share statics.

## Retry (2026-12-06)

- The first attempt didn't merge. Clippy `-D warnings` flagged a useless `.into()` on `bug_report_value()` (it returns a String now) in the options value match. The build then failed after a repair.
- This retry takes the same code onto current main and drops the `.into()`.
- `cargo clippy -p hst -p hst-base --all-targets -- -D warnings` is clean.
- `tools/check.sh -p hst-base bug_record` (14 tests) and `tools/check.sh -p hst options` (25 tests) pass.
- `reports_in_a_row_are_each_kept` failed again on main's `report.rs` ("the second report overwrote the first") and passes with the fix.

## Build note

- Test builds got killed by systemd-oomd while the user's games used about 12 GB. Running `check.sh` under `systemd-run --user --scope -p ManagedOOMMemoryPressure=auto` with `CARGO_BUILD_JOBS=1-2` got through.

## Not verified / not 1:1

- Not checked by hand on desktop that the game keeps focus. Not tried: this was an unattended run, and launching the game for checks is the user's call.
- The first press still opens the folder with `xdg-open`, which can take focus as before. Opening a window without raising it isn't reliably possible across desktops and Wayland, so the fix is to not open it again.
- If the player closes that window, later presses that launch don't reopen it.
- Menus aren't held to the original (no 1:1 needed).
- The reported "second press does nothing" wasn't reproduced.
- The stuck-mouse-button cause is a reading of the code, not checked live (unattended run, no launching the game for UI checks).
