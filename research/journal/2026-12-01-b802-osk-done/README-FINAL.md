# B802 On-screen keyboard: a Done key, and Start finishes

**Result: done.** Start on a pad now finishes the text from any key on the on-screen keyboard. The Done key is the
keyboard's last wide key, and the legend says so.

## Before
- The shared keyboard popup (`crates/hst/src/play/main_menu/osk.rs`) already had a Done key. Its label varies by
  screen: Done on the Mods search, Save for the online name, Join for Join by Code, Next name for tournament names.
  Pointer and tap already worked through its hit rect, so `pointer.rs` needed no change.
- A pad's Start also counted as ✕ on the Mods search and tournament keyboards, so it typed the letter under the cursor.

## What changed
- `osk.rs` `step`: the Start press (`Press.name`) now means Done from any key on the grid. The cursor moves onto Done,
  the confirm sound plays, and it returns `Did::Done`.
- `osk.rs` `legend`, used by `legend.rs`, `tour.rs` and the mods grid: shows "Start Done" (Act::Go: Start on a pad,
  Enter on a keyboard). On the Done key, when the text can't be accepted yet (blank name, short code), it shows no
  Start hint, because Start does nothing there. The legend matches what is handled.
- Keyboard Enter already finished every popup, and it is unchanged.
- The keyboard's N key is also mapped to `Press.name`. The typing systems consume it as a letter before the menu step,
  so it still types n.
- New test `crates/hst/src/play/main_menu/tests/osk_done.rs`:
  - Start from a letter, and ✕ on Done, both save the online name and close the keyboard.
  - A blank name refuses.
  - Tournament Start and Done both enter the name and open the next one.
  - Join by Code: Start and Join both join a valid code; a short code isn't joined.
  - A mouse click / tap on the Done key takes the name (hover only moves the cursor).
  - The legend shows Start Done.
- `mods_screen/osk_done.rs`: the Mods search's keys close with the text kept on Start and on the Done key.

## Check
- `tools/check.sh -p hst main_menu`: 403 passed.

## Notes
- On a letter key with a blank name the legend still shows Start Done: Start there moves the cursor onto Done (and
  refuses), which the legend-vs-handled test counts as handled. Only on the Done key itself is the hint hidden.
- Keyboard N not finishing depends on the typing systems running `.before(step)` (they do, all three).

## Not verified / not 1:1
- No live run on screen. The menus are ours, not the original's, so there is nothing to compare against.
- The chat typing box is not on the on-screen keyboard grid (`crate::chat` has its own typed box), so it is unchanged.
- The character select's name picker (`names.rs`) is a separate grid, and Start already finished the name there.
