# B1018: home pill row unreachable by pad/keys

Report: a player on Discord couldn't move the cursor to the home screen's pill row (Set your name / Settings / Donate / Quit) after an online match ended.

## Reproduced

Yes, as a failing test on main's code. New test `the_cursor_reaches_every_row` (`crates/hst/src/play/main_menu/clubhouse/tests_reach.rs`) walks ↑↓←→ from Match over 9 window shapes (21:9 to 9:19.5) × Menu Size 0.75–2.0 and asserts every home row is reached.

Before the fix it failed in 19 combinations, all missing exactly [Profile, Settings, Extras, Quit]. Examples: 4:3 at Menu Size 1.25, 16:10 at 1.5, 21:9 and 19.5:9 at 1.25, every portrait shape at 1.25 and up.

After the fix it passes. All 57 Clubhouse tests and 788 main_menu tests pass.

## Cause

Two ways the pill row became unreachable:

1. When the pills don't fit beside the Online toggle, they wrap onto their own line under it. But ↑ from a top tile always jumped to the toggle, and ↓ from the toggle always jumped to the top tiles, so the wrapped pill line was never a stop.
2. On wide windows at a bigger Menu Size, the toggle sits far left and the pills far right on its line. → from the toggle picked the nearer top tile below instead of the pills, and nothing else leads to them.

Either way the whole pill row was unreachable by pad/keys. Mouse and tap still worked.

Which layout a player gets depends on window shape and Menu Size, so this shows on a fresh launch too. Nothing tied to the online match itself was found: rows and layout don't depend on the online state.

## Fix

`crates/hst/src/play/main_menu/clubhouse/reach.rs`, called from `club_step`:

- ←→ from the toggle or a pill stays on that line.
- With the pills wrapped under the toggle: ↑ from a top tile goes to the nearest pill; ↑ from a pill goes to the toggle; ↓ from the toggle goes to the nearest pill; ↓ from a pill goes to the nearest top tile.
- With the pills beside the toggle, the old ↑/↓ rules (top tile ↔ toggle) stay.

## Not verified / not 1:1

- The reporter's exact screen after an online match was not reproduced in the running game. The online path wasn't played (it needs a second player). The test shows the row unreachable on the layouts above on a fresh launch; the guess is that the player's window shape and Menu Size gave one of those layouts.
- Not a gameplay change, so no original-game comparison applies. The home screen is ours.
- The list-style home (`HST_MAIN_STYLE=list`) wasn't touched; its rows are a plain list.
