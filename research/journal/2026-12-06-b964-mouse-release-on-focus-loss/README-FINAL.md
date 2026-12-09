# B964 — mouse button stuck after a click opens another window

**Bug.** In the menus, a click that opens another window (Save Bug Report opening its folder, a link) hands focus to
that window before the mouse button comes up. The game never gets the release, so Bevy's
`ButtonInput<MouseButton>` keeps Left "pressed". The next press is not a fresh press (`just_pressed` never fires),
so the next click does nothing. Bevy already releases keys on keyboard focus loss, but not mouse buttons.

**Reproduced:** yes. The new test `a_click_after_the_window_lost_focus_acts` in
`crates/hst/src/play/main_menu/pointer/tests.rs` (press on a row, `WindowFocused { focused: false }`, press again;
both must act) failed on main's code: the second press gave no acts.

**Fix.** The menus' `pointer` system (`crates/hst/src/play/main_menu/pointer/system.rs`) reads `WindowFocused`
messages (optional, so headless tests without the window plugin still run) and calls `release_all` on the mouse
buttons when the window loses focus. The button resource is shared, so the pause menu and other readers of the mouse
benefit too, while the pointer system runs (main menu and the open pause menu).

**After:** the test passes; all 12 pointer tests pass (`tools/check.sh -p hst main_menu::pointer`).

**Not verified / not 1:1:**
- Not tried by hand on a real desktop with a real file manager or browser window opening (unattended run; the test
  drives Bevy's input messages directly).
- The release happens only while the pointer system runs: in menus, and during play with the pause menu open. With
  the pause menu closed during play the system does not run, but nothing there needs a mouse click.
- Menus are ours to design, so no comparison against the original is needed.
