# F136 — roster on touch: slim strip while scrolled, big costume < > buttons

## Problem

On a touch screen the roster card kept its whole top band (thumbnail, stats, pills) while the character grid
was scrolled, so only one row of tiles showed. The costume's < and > were tiny halves of the costume pill, hard
to hit with a finger.

## What changed

- New module `crates/hst/src/play/main_menu/roster/touch_band.rs` (with `touch_band_tests.rs`, 4 tests):
  - On a touch screen (`Menu::settings_pill_room`), a full player card whose grid is scrolled down from its top
    (scroll line > 0 after clamping) folds its top band (146.7 mockup px) into a slim strip 26 px tall: character
    name and play style on the left, costume and hand pills on the right. The grid grows up into the freed room
    and keeps the same foot.
  - Scrolled back to the top, the band is whole again.
  - Implemented as a per-card copy of the column layout (`Columns::slimmed`), used by `Menu::view`, `on_view`, the
    draw, and `scroll_by`. `menu_impl.rs` has a one-line change so scrolling clamps to the card's current layout.
- Costume < and > are two round buttons over the bottom corners of the thumbnail (the Favorite star stays top-right).
  Each tap area is `MIN_TAP` = 44 pt × 448 / 560 = 35.2 menu units each way (44 pt on a phone at its Auto Menu
  Size, more on a tablet), each on its side of the thumbnail's middle so they never overlap; on a narrow
  thumbnail (four cards on a phone) a tap area reaches past the thumbnail's side, over the card's padding or the
  grades (no taps there). `menu_impl.rs` (outside the task's files) gets the one-line `scroll_by` change above.
- On touch with the band whole, the costume pill's two invisible halves no longer take taps; in the slim strip
  they do (the strip has no room for the big buttons). Off touch nothing changes.
- The buttons show when the card is this device's, not ready, and there is a costume to step to (a computer
  player on Random: its difficulty).
- In the slim strip, the band's normal draw runs and is then dropped (quads and hits truncated), so the card's other
  variables stay as they were. The online device icons are redrawn after.

## Checks

- `tools/check.sh -p hst main_menu`: 864 passed.
- Shots with `HST_TOUCH=1` (in `context/f136/run1/`, not in git):
  - 874×402 (19.5:9 phone) and 1024×768 (4:3).
  - At the top: the whole band, with < > on the thumbnail.
  - Scrolled: the slim strip, and 2 tile rows plus a peek on the phone, instead of 1.

## Not verified / not 1:1

- Not tried on a real phone or with a real finger. The shots were driven by arrow keys on the desktop. Tap sizes are
  checked by unit tests (rect sizes in pt at the phone's Auto Menu Size).
- The slim strip has no big costume buttons: its costume pill's halves take the taps (each small, but the 44 pt tap
  ring of B1079 applies), and its hand pill too.
- In the slim strip the band is drawn and then dropped (quads and hits cut back), the online device icons drawn
  again after; anything added to the band's draw later goes with it in the strip.
- No animation between the band and the strip; it switches at once.
- The costume pill still shows L1/R1 key caps on touch. Hiding the touch glyphs is other tasks (B1084, F135b).
- A tablet's 44 pt is reached by a margin (35.2 units there is about 60 pt). A Menu Size set below Auto on a phone
  shrinks the buttons below 44 pt, as every menu button does.
- Menus do not have to match the original (PLAN.md), so no PS2 comparison applies.
