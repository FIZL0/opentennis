# B1031 — no room kept for a touch-pad top row that isn't drawn

## Report

User 2026-12-08: on touch, stop reserving room for the shoulder row (L1, R1, Select, Start) where it isn't needed. Hide it in the main menus, where every option can be tapped, and don't push the menu down for it. In a match, the score panel dropped below `top_row()` even with no top buttons on screen.

## Reproduced: yes

On main, with `HST_TOUCH=1` desktop `--shot`s, phone `HST_SIZE='852 393' HST_SAFE=59,0,59,21`, tablet `HST_SIZE='1024 768'`, and `HST_MENU=main` (with `HST_KEYS="3:ArrowRight 4:ArrowLeft" --shot-at 7` so the pad shows):

- The Clubhouse showed a top row of "Settings" and two "Online on/off" buttons.
- The Online toggle and the Set your name / Settings / Donate / Quit pills sat a band lower to make room for that row.
- Without the pad on screen (a plain `HST_MENU=main` shot with no pad drawn), the Clubhouse was still pushed down the same way.

Shots: `context/b1031/before/` and `context/b1031/after/` (phone-menu, phone-menu-pad, tablet-menu, tablet-menu-pad, phone-match, tablet-match).

After the change there is no top row on the Clubhouse, and the toggle and pills sit at the top of the view, with and without the pad.

## What changed

- `touch_pad.rs`: `menu_row_off` blanks the shoulder row's words on the main menus. It applies when no match is on; the pause over a match keeps them, since Start resumes from there. `hidden_with` takes the row off the pad, and the browser pad gets the same blank words.
- `touch_pad.rs`: new `row_drawn()` is true when the pad is shown, not in Edit Touch Layout, and a row button is not hidden. `top_row()` returns 0 and `row_box()` returns None unless `row_drawn()` holds. So the menus (`safe_reach::of_window` → `Reach.row`, the Clubhouse room `club_view`, lobby and character-select `pad_drop`) and the match's score panel, camera hint and replay hint (`panel::Room`, `touch_drop`) make no room for a row that isn't drawn.
- `online/lobby.rs` (not on the task's list): `lobby_sides` gated the lane between the stick and the face buttons on `reach.row.is_some()`, as a stand-in for "touch on". With the row gone from the menus, that would have dropped the lane. It now gates on the stick and face boxes alone, which exist only with the pad.
- `safe_reach.rs`: the `Reach.row` doc now says it is None while the row isn't drawn.
- Test: `touch_pad_blank_tests::main_menus_have_no_shoulder_row`.
- Checks: `tools/check.sh -p hst-play touch_pad` (18 pass), and `-p hst` for `safe_reach`, `pad_lane`, `lobby`, `clubhouse`, `roster` and `settings_pill`. All pass.

## Decisions

- "Main menus" means no match running: the Clubhouse, mode menus, select screens and the result screen. The pause keeps its row, because it is over a match and Start resumes from there.
- In a match, the pad's top row (Pause, Camera, Emote) is drawn whenever the on-screen pad is. Desktop shots show it, as did B1004's. So there the score panel still sits under it. The panel goes to its normal top only when the row is not on screen: a controller took over and the pad hid, or Edit Touch Layout is open.
- Removing the match's Pause, Camera and Emote buttons was not asked for, and would leave touch players with no pause, so they stay.
- The tests' `touch_grid` still models a drawn row, since it lays out the case where one is. It is unchanged.

## Not verified / not 1:1

- No real phone or tablet was used. All checks are desktop `--shot`s with `HST_TOUCH` and `HST_SAFE`.
- The match case with the pad hidden (a controller in use) was not captured. `--shot` runs read no gamepad, so the pad cannot be hidden that way in a shot. `top_row()` returning 0 there follows from `row_drawn()` (the pad is not shown).
- The user wrote that a match has no top buttons yet. In our build it does (Pause, Camera, Emote), so the score panel keeps its drop under them in a match with the pad showing.
- Front-end and presentation only. Nothing in gameplay changed, and there is no original to match.
