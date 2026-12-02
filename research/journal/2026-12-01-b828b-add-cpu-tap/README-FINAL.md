# B828b: tap an open Add CPU card to add a computer

Mouse/touch: a click or tap on an open "✕ Add CPU" card adds a computer there and opens its pick, like ✕ on it
(B828a). Hovering does nothing.

## What changed

- `roster/card.rs` (`add_com_card`): the open card now registers `Act::Grid(p)` over its rect. It was not on the
  task's file list, but without a hit rect there was nothing to click. `Grid` is not in the hover filters, so
  hovering does nothing. A drag on it sends a scroll for that column, which does nothing because no one drives an
  open slot.
- `pointer/point.rs`: `Act::Grid(p) if tap` calls the new `Menu::add_com_tap(dev, p)`. It is allowed for 1P's
  device or a seatless pointer (the mouse while a pad is 1P), the same rule as F33's Remove pill. It requires
  `select_cards(lead)`, no card carried, and `add_com_slot(p)`, then calls `add_com_at(p, lead)` so the new
  computer's pick opens for 1P's device.

## Checks

- New pointer test `click_on_an_open_card_adds_a_computer` (doubles, 1P keyboard ready): hover on 3P's open card
  does nothing; tap adds a computer and opens its pick for 1P; tapping a face picks it and 1P is back on its own card.
- Two older pointer tests (`taps_from_main_menu_to_match`, `wide_window_hits`) asserted no hit over 2P's open
  column. Updated to expect `Grid(1)`.
- `tools/check.sh -p hst main_menu`: 1072 passed.

## Not verified / not 1:1

- Original: none. The front-end is ours to design, not part of the original game.
- Not tried live with a real mouse or touch screen; covered only by the hit-test tests above.
