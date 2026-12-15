# F144 — roster on touch: a tap while scrolled unfolds the card's band

## Problem

On a touch screen, with a roster card's grid scrolled (its top band already folded into the slim strip, F136), tapping
a character tile picked and confirmed them at once. The player never saw their stats or set the costume.

## What changed

- `crates/hst/src/play/main_menu.rs`: new per-player flag `band_open: [bool; 4]` on `Menu` (the field and its default,
  two lines).
- `crates/hst/src/play/main_menu/roster/touch_band.rs`:
  - `slim_card` is false while the flag is set, so the band is whole.
  - `Menu::unfold_band(p)` sets the flag when the card currently shows the slim strip, and reports whether it did.
  - `Menu::fold_band(p)` clears it.
- `crates/hst/src/play/main_menu/pointer/point.rs`, `Act::Cell` tap: if the card was slim and the tile is not a full
  face, the tap picks the tile (sound 0, also when it is already the picked tile) and unfolds the band. It does not
  confirm (no OK). The grid's scroll position does not change. The next tap, with the band whole, confirms as before.
- `Act::Scroll` from the column's own device (a finger drag on the grid, and the mouse wheel) clears the flag first,
  then scrolls, so the band folds back into the slim strip.
- Test `a_tap_while_scrolled_unfolds_the_band` in `crates/hst/src/play/main_menu/roster/touch_band_tests.rs`, on a phone
  (874×402) and a 4:3 tablet. It taps a tile while scrolled and checks: picked, not ready, card columns not slim,
  costume arrows shown, scroll unchanged. A scroll drag makes the card slim again. A tap on the picked tile unfolds
  the band. A further tap makes it ready.

## Checks

- `tools/check.sh -p hst touch_band`: 5 passed.
- `tools/check.sh -p hst main_menu`: 895 passed.
- Shots at 874×402 with `HST_TOUCH=1`, `HST_MENU=chars`, scrolled with ArrowDown (in `context/f144/run1/`, not in git):
  - `slim-phone.png`: the slim strip, with 3 rows of tiles.
  - `open-phone.png`: the band whole (thumbnail, stats, costume < >, hand pill). The grid is at the same scroll, and
    the picked tile is still on view.

## Not verified / not 1:1

- The open-band shot was not made by a real tap. `HST_KEYS` has no tap step, so the shot was drawn with a temporary,
  uncommitted override that forces the flag on. That is the same drawing path the tap sets. The tap itself is covered
  by the unit test. Not tried on a real phone.
- The mouse wheel over a column also folds the band, since it sends the same scroll act as a drag. On touch this only
  matters with a mouse attached.
- Unfolding the band shrinks the grid back, so the tapped tile can fall below the view on a short card. The grid is
  kept where it is, as asked, and is not re-scrolled.
- Menus do not have to match the original (PLAN.md), so no PS2 comparison applies.
