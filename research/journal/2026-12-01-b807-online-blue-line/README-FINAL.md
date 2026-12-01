# B807: Online menu blue line and Team up scrolling the page

## Problem

- The Online menu showed a stray blue line across its background.
- Team up's ↑↓ scrolled the Online page behind its popup and moved the page's hand.

## Findings

- The blue line was the Online menu's scroll bar from `home::scrolled` (B695). On a short view (1280×720 window, where the Relay row does not fit) it draws a track and a blue thumb at a fixed x (`rects[0][0] + 205`). Since the bars widened, that x lands down the middle of the column, behind the coloured bars, so it reads as a thin vertical blue line through them.
- `team_ask` reuses `Menu::sel` for the popup's row. `online_screen` scrolled the page to, and pointed the hand at, `m.sel`, so the popup's ↑↓ moved the page behind it.

## Change

- `online_screen` (crates/hst/src/play/main_menu/online.rs): still scrolls the rows so the chosen one stays on the page, but drops the bar's quads (truncates `Draw::out` back to its length before the `scrolled` call). The page has no scroll bar now.
- New `online_back_row(m)` picks the row the page scrolls to: Team up while its menu is open, the name/code popup's row while one is up, else the chosen row. The back page's hand stays on Team up while the popup is open.

## Test

- `team_menu_leaves_the_online_page_still` (crates/hst/src/play/main_menu/online/team.rs): on a view short enough that the Online page scrolls (32:9 at 2× menu size), draws the page before Team up opens and after each of eight ↑/↓ presses in it and Cancel, and checks the same rows are drawn at the same rects every time (it fails without the fix: the page scrolls back to Singles/Doubles).

## Shots

- `context/b807/run3/` (not committed): `online.png` shows no blue line; `teamrow.png` shows the Team up bar chosen; `teamup.png` shows the Team up popup on Cancel with the page behind unmoved.

## Not verified / not 1:1

- The front-end menu is ours by design (PLAN: menus need not match the original), so there was nothing to compare with the original.
- With no scroll bar, nothing on the Online page shows that the Relay row is below the bottom on a short window. It scrolls into view when the cursor reaches it, as before.
- Only the Online menu's Team up popup was checked for the back page not moving. The lobby's Team up popup draws over the lobby, which scrolls by its own per-seat state, not the popup's row.
