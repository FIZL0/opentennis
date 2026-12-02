# B817 Main menu: Start opens Settings; Extras is Donate

On the main menu, Start opens Settings, and the Extras tile is now Donate.

## What changed

- Start on the main menu opens Settings (the Display tab). On a pad that is Start; on the keyboard it is Enter, as on the Controllers screen. Back from Settings returns to the main menu on the tile that was highlighted, through the B815 opener memory (`club_chose`).
- New module `crates/hst/src/play/main_menu/start_settings.rs`. Its predicate `start_opens_settings` is true only on the main menu with nothing open over it: not on the Continue screen, not over new-version or stale popups, pad takeover, mod asks, or switch/reset asks. The module also has the step and its tests.
- On the keyboard, Enter is therefore Start on the main menu. The bound ✕ key (J) and Space choose a tile. The legend shows "Enter Settings" (on pads, the Start/Menu/Options/+ glyph), and Choose shows J only: the main menu's rows use Act::Select instead of Act::Ok. With an overlay open, Enter is ✕ as before.
- The Extras tile and pill, and its page title, read Donate. The page keeps its Support my work tile and Ko-fi link and their wording (support my work, never the game). Code names stay Extras.

## Tests

`tools/check.sh -p hst start_settings` (3 tests): Start → Settings → back lands on the Gauntlet tile, on a pad and on the keyboard; the legend has Go "Settings", and the tile and title read Donate; no Start over the Continue screen.
`legend` (6, including the handled-vs-legend probe) and `main_menu` (519) pass.

## Shots

Captured in `context/b817/run1/` (git-ignored), with `HST_CLUB_HOUR=12` and `HST_MENU=main` at 1280x720 (16:9) and 960x720 (4:3), and `HST_MENU=extras` at 16:9:
- The Donate pill at top right, beside Mods, Settings and Quit.
- The footer's "Enter Settings".
- The Donate page title.

Checked by eye.

## Not verified / not 1:1

- The front-end is ours to design (PLAN.md), so there is nothing in the original to match.
- Start → Settings was checked by tests and the legend shot, not by pressing a real pad in a live run (shot runs read no pads, P62).
- The list-style main menu (`HST_MAIN_STYLE=list`, a debug style) has no tile memory: back from Settings opened by Start lands on its Settings row.
