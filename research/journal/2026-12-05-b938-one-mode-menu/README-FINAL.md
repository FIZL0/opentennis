# B938: online lobby, one mode menu for every mode change

Every mode change in the online lobby now goes through one Mode menu. Before, there were three different ways to
change mode, and they did not agree with each other (user 2026-12-05).

- Before: the host's mode pill cycled Singles → Doubles, then opened a separate Tournament popup (Singles / Doubles /
  Back). In a team-up or Tournament lobby it opened a 7-row Team up list. The Clubhouse Tournament tile showed the
  Tournament popup over Who's playing?.

- Reproduced: yes. A test on main's code (△ on a plain Singles lobby should open a menu and send nothing) failed:
  the pill cycled straight to Doubles. Evidence: `context/b938/before.txt` (not in git).

- Fix: new module `crates/hst/src/play/main_menu/online/mode_menu.rs`. The Mode menu is grouped:
  Match [Singles | Doubles], Tournament [Singles | Doubles], Team up [Gauntlet | Challenge | Daily challenge], Cancel.
  - The Mode pill (△/□, Tab, ✕ or a tap, and □ on the online select) always opens it on the lobby's current mode.
    A green dot marks the current mode.
  - Arrows move in 2D: ← → along a group without wrapping, ↑ ↓ between groups on the nearest column, wrapping
    Cancel↔Match. ✕ or a tap picks. ○, a tap off the box, or Cancel closes with nothing changed.
  - Picking the current mode sends nothing. Match picks send "Doubles(d)", which also leaves Tournament or team-up.
    Tournament picks set the cup format; a cup under way keeps its format. Team up picks switch team mode.
  - Deleted: the old `cup_format.rs` popup, the Team up list (`LOBBY_ROWS`), and the pill's cycling
    (`mode_cmd` / `mode_next`).
  - Legend over the menu: Move (all four arrows) / Choose / Cancel.

- Tournament tile: opens the same menu over Who's playing?, cursor on Tournament: Singles. Tournament picks set the
  cup format there. A Match pick or a Team up pick leaves the cup page for the lobby in that mode.

- Decision: ○ / Cancel on the menu from the Tournament tile now just closes the menu, and the singles cup lobby is
  kept. Before, Back on the old popup left the lobby. A second ○ is the page's Back, as before. Reason: the task says
  circle cancels, and Cancel means "keep the mode".

- Layout: the box is centred under the lobby's header and shrunk uniformly to fit (B936b rules).

- Tests: new `crates/hst/src/play/main_menu/online/mode_menu_tests.rs`. It covers every mode once; the pill opens the
  menu from every mode four ways; every choice switches to its mode by keys and by tap from every mode; 2D arrows; no
  other mode popup is left, including the tile path; and the menu fits at 4:3, 16:9, 21:9 and phone sizes in landscape
  and portrait. Existing tests updated in `popup_focus.rs`, `tests.rs`, `cup.rs`, `hosts_tests.rs` and
  `tests/remove_square.rs`. `tools/check.sh -p hst main_menu`: 683 passed.

- After shots, taken with `HST_MENU=lobby-mode tools/shot.sh` (new shot state `lobby-mode`, added for this task):
  `context/b938/after-1280x720.png` (16:9), `after-844x390.png` (phone landscape), `after-390x844.png` (phone portrait).
  Not in git.

## Not verified / not 1:1

- The original game has no online lobby, so there is nothing to compare against it. The front-end is ours to design
  (PLAN.md).
- The tests use a fixed-width test font. The real font's fit was checked only by the three screenshots.
  "Daily challenge" is shrunk to fit its pill on narrow sizes.
- Not tried on a real phone or touch screen. Taps are checked by tests only.
- No shot of the menu over Who's playing? (the tile path). That path is tested only.
