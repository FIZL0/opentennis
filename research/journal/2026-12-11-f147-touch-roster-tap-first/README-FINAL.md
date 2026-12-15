# F147 — roster on touch: the card waits for a tap before it shows a character

## Problem

On a touch screen, the roster card the touch device picks for showed a character at once: the band (thumbnail, costume
< >, pills, stats) was open at the top before any tap, and the header named a character the player had not chosen.

## What changed

- `crates/hst/src/play/main_menu/roster/touch_band.rs`:
  - On a touch screen (`settings_pill_room()`, select screen `Screen::Chars`), the card the touch device picks for
    (`driven(Dev::Keys)`, not ready, not compact) waits for a tap (`Menu::tap_first`, `face_hidden`).
  - Until a face is tapped: the top band stays folded into F136's slim strip at any scroll, with only "Tap a player"
    in it (no thumbnail, costume < >, pills, stats). The header's character name reads "-". The grid shows no cursor
    fill, no own-tile tint and no 1P tag. The legend drops "Favorite".
  - `confirm`: the Confirm button sits in the card's footer at its right end, where "Ready!" shows after picking.
    It is seat-coloured, its tap is at least MIN_TAP (44 pt on a phone) tall, and it stands on the footer and overlaps
    the grid's bottom edge a little. It sends ✕ (`Press OK`), which picks the face shown.
- `crates/hst/src/play/main_menu/pointer/point.rs`, `Act::Cell` tap: a tap on a face sets the new `Player.shown` flag
  and opens the band (`show_face`) and moves the cursor there. It never confirms, even on the same face again. Another
  face just previews it. A full face (every costume taken) shows nothing and buzzes, as before.
- `keys_show_face`, called from `crates/hst/src/play/main_menu/step_sys.rs`: a real key on the keyboard's card (a
  tablet's keyboard) shows the face first, so the keyboard flow picks as off touch.
- `Player.shown` lives on `Player`, so a fresh select (`Player::fresh`) starts hidden again. Backing out of Ready keeps
  the face shown.
- After a tap, F136/F144 behave as before: a drag folds the band into the strip (now naming the character), a tap opens
  it again. Confirm stays in the footer.
- Pads and desktops are unchanged.

## Checks

- `tools/check.sh -p hst main_menu`: 922 passed.
- New `crates/hst/src/play/main_menu/roster/touch_tap_tests.rs`: nothing shows before a tap (phone 874×402 and a 4:3
  tablet); a tap shows the band and a finger-sized Confirm and does not pick; a second tap and a tap on another face
  do not pick; Confirm picks the face shown; off touch a click picks; a full face shows nothing; un-ready keeps the
  face; a key shows it.
- `touch_band_tests.rs` (F136/F144) and `touch_reach_tests.rs` now start from a tapped face. The F144 test's "second
  tap confirms" became "Confirm confirms".
- Phone-size shots at 874×402, `HST_TOUCH=1`, `HST_MENU=chars`, grid scrolled to the top with ArrowUp keys (in
  `context/f147/run1/`, not in git):
  - `before-top.png`: old, Cody's band, stats and pills at the top before any tap.
  - `after-top3.png`: new, "Tap a player", header "-", no highlighted tile.
  - `after-tapped-top.png`: the band whole, with the Confirm pill in the footer.
  - `after-tapped.png`: tapped, grid scrolled; the slim strip names the character, and Confirm is there.

## Not verified / not 1:1

- The before and tapped shots were drawn with a temporary, uncommitted override that forces the hidden or shown state,
  since `HST_KEYS` has no tap step. The tap itself is covered by the unit tests. Not tried on a real phone.
- The footer still says where the cursor is ("3 of 15 in Hot Shots Tennis") before a tap.
- A computer player's card picked by touch still shows "COM - Lv" in its header before a tap.
- Menus do not have to match the original (PLAN.md), so no PS2 comparison applies.
