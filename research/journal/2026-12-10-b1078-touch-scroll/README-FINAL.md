# B1078 — touch scrolling in menus works like a phone

## Problem

On touch, menu scrolling did not feel like a phone:

- A finger going down selected the row under it, so a drag selected whatever it started on.
- A drag stepped the cursor every fixed 40 px, whatever the row height.
- A sideways wobble on Settings pressed left/right and changed a value.
- There was no momentum: a flick stopped dead.
- Dragging past a list's end wrapped round to its other end.

## Reproduced

Yes. New tests in `crates/hst/src/play/main_menu/pointer/drag_tests.rs` drive the real `pointer` system with touch events, in fixed 16 ms frames. On main's code all 7 tests written then failed (before log: `context/b1078/run1/before.log`):

- finger-down sent a Row hover (a selection);
- a 90 px drag over 30 px rows gave 2 steps, not 3;
- a sideways drag sent a left press;
- no steps after a flick;
- on the real Settings page, a downward drag at row 0 wrapped the cursor to row 6.

After the fix all pass, plus a real-roster test: 40 mod characters, the grid scrolls down by drag, nothing is picked, and it scrolls back and holds at the top. All 830 `main_menu` tests pass.

## What changed

- New module `pointer/fling.rs`:
  - Past an 8 px slop (in 448-high units), a press becomes a drag, never a tap. The drag is locked to one axis.
  - The list follows the finger by whole rows, rounding to the nearest row. The row height (the usual gap between neighbouring rows) is measured from the screen's own hit rects: the roster uses its column's tiles, lists use Row/Tile rects, and a screen with no rows drawn falls back to the old 40 px.
  - Rows that only stack get no sideways axis.
  - Released at 250 px/s or faster (speed measured over the last 0.1 s), it flings. Speed decays exponentially, falling to 1/e in 0.35 s, and stops under 25 px/s or when the screen changes.
  - A finger down on a fling stops it, and that touch is not a tap.
- `system.rs`: no hover or select on finger-down. A still tap selects and chooses on lift, as before.
- New act `Drag(Press)`, handled by `Menu::drag_step` in `point.rs`: it does the arrow's step, undone if it would wrap round the list end, leave the screen, or produce anything other than a sound. `choose()` is split into `cursor_swap()` so the current cursor can be read.
- Two old tests updated: no selection on finger-down, and a held drag followed by lift.

## Not verified / not 1:1

- No live `HST_TOUCH=1` drag on the roster and Settings. This machine has no touch device, and a virtual uinput touchscreen would land on whatever window is under it on the shared desktop, which may be other agents' windows. The system-level tests use the real Settings and roster hit rects instead. Someone should try it on a phone.
- Not pixel 1:1. The menus' lists only scroll a whole row at a time and follow their cursor, so the list moves one row per row height of finger travel, and the cursor (highlight) moves with it. True pixel-offset scrolling would need each screen's draw changed.
- Row heights measured per screen (default state, 4:3; the usual gap between rows): Clubhouse 56, Display 28.6, Tournament 32, Gauntlet ladder 36, Mode 64, Mods 22–40 (mixed tiles and rows). Screens that draw fewer than two rows in their default state (Challenge list with no challenges loaded, Online, Lobby, Extras) fall back to the fixed 40 px step; the online lobby browser's default rows sit side by side, so a vertical drag there moves nothing until it lists stacked rows. Not checked with real lobby / challenge data.
- Follow-up filed for true pixel scrolling of the row lists (list moves under a still highlight).
- The fling constants (slop, 250 px/s, 0.35 s) are chosen to feel phone-like. They are not measured from a device.
- Menus do not have to match the original (PLAN.md), so no PS2 comparison applies.
