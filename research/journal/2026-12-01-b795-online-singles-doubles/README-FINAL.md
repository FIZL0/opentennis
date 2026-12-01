# B795 Online Singles put players in a doubles match

## What was going on

Two causes.

1. Two hst windows on one computer share one controller. Controllers are read in the background (SDL's background joystick events), so one press reached both windows. Seen live with two release builds and a virtual pad: one press moved both windows, and the "Controller detected" prompt showed in both. In a Singles lobby the guest's mode pill said "Swap team", and the guest's □ is that button. The same □ reached the host window, where □ on the select cycles the lobby's mode Singles → Doubles, so the lobby became doubles for everyone.

2. Two machines. Quickplay picks a lobby from the lobby list, and that list can lag a host's mode switch (the earlier journal 2026-11-30-f9a-online-cup-live saw a doubles lobby still listed as "Singles 1/2"). The joiner never checked the room it got, so Online > Singles could seat you in a doubles lobby.

## Fixed

- Quickplay's join (hst-base `net.rs`, new `join_quick`) leaves a lobby whose first room is not the mode it asked for, before taking a seat. Quickplay then goes on to the next lobby, or hosts its own. Find and Join by Code are unchanged.
- Online, the menus drop a controller's presses while the window is not focused (`main_menu.rs`: `track_focus` + `pad_heard`). Keyboard and offline menus are unchanged.
- A guest in a Singles lobby sees "Singles" on the mode pill instead of "Swap team" (`online/lobby.rs`). Doubles still shows "Swap team".

## Checked

- Test `online_singles_quickplay_leaves_a_lobby_gone_doubles` (hst-base, loopback host + guest): a Singles Quickplay join into a doubles lobby ends unseated without showing the lobby; a doubles one takes the seat. It fails with the guard disabled.
- Test `online_singles_pad_only_drives_the_focused_window` (hst).
- Live with the fixed build: two windows met in one Singles lobby over LAN. The guest's pill read "Singles". The virtual pad's □ and ✕ with neither window focused changed nothing, and the lobby stayed Singles.

## Not verified / not 1:1

- The user's exact steps were not reproduced up to the doubles flip on the old build. The live run confirmed one pad driving both windows, and the flip follows from the host's □ code path. I never got the pad seated as 1P in both windows before the fix.
- Not checked live: a pad working in the focused window (unit test only; focusing a window would take the desktop from the user). The Quickplay fix was checked only on loopback, not against a real lagging list.
- The takeover prompt still pops up in an unfocused online window, where the pad can't answer it now. Filed as B796.
- In-match input is not covered. The focus guard is for the menus only.
- Quickplay checks Singles/Doubles only. A lobby that became a Tournament since it was listed is not checked.
- The original game has no online play, so there is nothing to match.
