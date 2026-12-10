# F135 — touch menus without face buttons

On touch (HST_TOUCH, phones, browser touch) the menus show no stick and no face buttons when no match is on. Every menu
action can be done by tapping (F135a gave each legend action a tap). A match keeps the pad, and so do its pause and
results screens.

## What changed

- `hst-play/src/play/touch_pad.rs`: `tucked()` is true when no `Game` resource exists (set in `menu_form`) and Edit
  Touch Layout isn't open. While tucked, nothing is drawn, `zones` and `row_drawn` are empty, and `drive` takes no
  fingers (held ones are let go), so every tap reaches the menu. The gamepad stays connected, so its seat is kept.
  Tests: `touch_pad_tucked_tests.rs`.
- `hst-base/src/web.rs`, `web/touch.js`: `hstTouchTucked(on)` hides the browser pad the same way.
- `safe_reach`: no code change. It follows `touch_pad::zones`, `face_left` and `row_box`, which are None while tucked,
  so the menus keep no room for the pad.
- `main_menu/title_bar.rs`: on touch (`taps_only`), a yellow "< Back" pill is pinned top-left (Anchor::Sides) on every
  page with a title tab: Daily, Gauntlet, Challenge, Tournament, Continue, Settings, Mods, Find a lobby, the online
  lobby, the roster and Mode. The tab moves right by `lead()` (74 units) to make room. A tap is ○. `slide/zoom.rs`
  follows the moved tab.
- `court_picker.rs`, `umpire_picker.rs`: the pickers cover that corner, so on touch their header has its own Back pill
  (`title_bar::panel_back`), with the title moved past it.
- `roster/card.rs`: on touch with no controller or keyboard seat, an open seat says "Tap to join" and a tap joins.
- Tests: `touch_back_tests.rs`. On 9 pages at 19.5:9 and 4:3, the Back pill is drawn, it is the topmost hit under its
  middle, nothing tappable sits under it, and a tap on it does what ○ does. The tab clears the pill. The pickers' Back
  closes the picker.

## Checked

`tools/check.sh -p hst` (946 passed) and `-p hst-play touch_pad` (27 passed). `HST_TOUCH=1 --shot` at 874×402 (19.5:9)
and 1024×768 (4:3) on the Clubhouse, Court and Umpire pickers, the roster, Daily, Gauntlet, Tournament (local and
online), Settings and the online lobby (`context/f135/run1`, `run2`). Every shot had no pad, Back top-left, and only one
Back.

## Not verified / not 1:1

- The front-end isn't 1:1 with the original (PLAN.md), so nothing was compared against it.
- I didn't try the browser pad (`web/touch.js`) in a real browser. Only the build and its wiring were checked.
- I didn't test on a real phone. Only `HST_TOUCH=1` desktop shots and unit tests were checked.
- Seat hold (B656): with menus taps-only, joining by tap seats the keyboard, not the touch pad. So when a controller
  connects, `touch_held` may not keep the touch seat the way it did. I didn't check this on a device.
- Some prompts on the pages still show button glyphs on touch: Settings' L1/R1 tab hints, and the roster's "✕ Add CPU"
  and "Connect a controller to join". These are out of scope here.

## Review

A fresh spec review found a bug: the browser pad was told only when a match started or ended, so Edit Touch Layout in a
browser would have hidden it. Fixed: `menu_form` now tells the page whenever `tucked()` changes. Filed as F135b: the
other ✕ join lines (Clubhouse, Assign, and the roster once 1P sits as the keyboard) and the leftover button glyphs.
`taps_only` follows the page's touch flag, not the pad. With Edit Touch Layout open, the Back button still shows, which
is harmless. The `FRONT` static is shared across the process. Only tests holding `HELD` set it, and the editing test
resets it.
