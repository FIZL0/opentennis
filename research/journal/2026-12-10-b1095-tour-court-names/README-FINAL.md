# B1095: tournament setup court names on the European disc

## Task

On the tournament setup screen, the Courts and Final On dropdowns showed "Review the match conditions on..." for every court instead of the court names, on the user's European disc (SCES-54535). On our US disc the names read correctly. Find which disc text or mod setup makes `court_title` pick the wrong message, and fix it.

## Cause

The European disc's menu text table (message0.dat) has 20 extra memory-card lines ahead of the menu entries. Before B1094 the menus read it at the US places as-is, so the court-name entries landed on Challenge help lines. Read unshifted, the first four courts' entries are "Review the match conditions on the left side of the screen." and the fifth is the Sets choice's words, "1 set,  2 sets,". That is exactly the list in the user's photo (`context/notes/uploads/20261210-104850-image.png`), which also shows "1 set, 2 sets," as a list item.

No mod setup is involved: `court_title` uses the disc text for the eleven disc courts.

The photo was taken 2026-12-10 10:48. B1094's fix (shifting the European table to the US places, `crates/hst/src/play/main_menu/disc_text.rs`) was committed 11:39 the same day, so the user's build predated it. The same root cause as B1094; B1095 needs no further code change in `court_title`.

## What changed

- `crates/hst/src/play/main_menu/court_mods.rs`: new test `european_disc_courts_read_their_names`. It reads the European disc's table unshifted and checks it reproduces the photo's list (the "before"). It then checks `court_title` through the current `disc_text::messages` gives every court's name, "North Academy Grounds" through "Miyabi Tennis Grove", with none empty and none a help or umpire line (the "after"). The test is skipped without `fixtures/discs/SCES-54535.iso`.

## Checked

- `tools/check.sh -p hst court_mods` passes (5 tests).
- The first run of the test showed the unshifted court 4 as "1 set,  2 sets, ", matching the photo.
- Reproduced from the disc's own data, not on the user's machine.

## Not verified / not 1:1

- Not tried on the user's machine or build. The user needs a build with B1094 to confirm the Courts and Final On lists now show names.
- The tournament screen itself was not screenshotted on the European disc. The test checks `court_title`, which the Courts and Final On lists in `tour_screen.rs` call.
- Other European languages are not checked. Only the English menu archive (MENU00B.XB0) is read, same as before.
