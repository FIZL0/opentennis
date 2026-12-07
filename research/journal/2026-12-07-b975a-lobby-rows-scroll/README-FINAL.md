# B975a — Online lobby rows scroll when they don't fit

## Report

B975 fixed the lobby's size to the window (`online/lobby_scale.rs` `fits()`), but that check left out three
things that take room from the rows: the relay notice band, a doubles cup's team line, and the touch pad lane
at its 0.6 floor. With those up, the seat cards (over the settings strip, then Leave and Start) could lose
their row of tiles. This task makes the rows area scroll when it doesn't fit.

## Reproduced

Yes, by a test. `relay_band_keeps_a_row_of_tiles` (`crates/hst/src/play/main_menu/online/lobby_scroll_tests.rs`)
failed on main's code: "2.3333333 1.5 doubles true: the cards lose their tiles". That is 21:9 at Menu Size
150% with the relay band up; the card height was 180 units, too short for a row of tiles.

No before screenshots. The release build for them failed because it picked up half-made edits, so the test
is the before proof.

## Fix

- New module `crates/hst/src/play/main_menu/online/lobby_scroll.rs`. On the lobby pages (online lobby and online
  select) the rows area is laid out as much taller as the cards need. `Columns::short` in `roster.rs` measures
  the shortfall, doubled for cards in two rows of two. The area is shifted up by a kept offset, held in a new
  `Menu` field `lobby_top`.
- `Menu::columns()` now goes through `columns_at(rows)` and `lobby_foot()` through `lobby_foot_at(rows)`
  (`menu_impl.rs`, `lobby.rs`).
- Quads and taps drawn in the area are cut to it: from the cards' unscrolled top (under the header, relay band
  or team line) down to the view's foot above the legend. So the header and key legend stay fixed, and nothing
  scrolled away can take a tap. A thin scroll bar sits in the margin right of the cards.
- `fit_grid` (`main_menu.rs`) calls `lobby_scroll::follow` each frame. It moves the offset just enough to show
  what the cursor is on:
  - on the lobby: a seat's card (down to its tiles), a setting cell, Start/Ready, Leave, or the Match picker.
    The top bar's buttons don't move it;
  - on the select: this machine's first player's card, down to its tiles.
  If an item is taller than the area, it is followed from the top.
- The mouse wheel and a finger drag step the cursor on the lobby, so they scroll it too, as Settings pages do.
- Where the rows fit, nothing changes: offset 0, no clip, no bar.

## Tests

`lobby_scroll_tests.rs`, all passing. The whole `main_menu` suite passes: 751 tests.

- `relay_band_keeps_a_row_of_tiles`: the failing case above, fixed.
- `follows_the_cursor`: every item, both directions, at relay lobbies that scroll (21:9 and 1:1 at 150% and 200%).
- `taps_cut_to_the_area`.
- `fits_without_scrolling`.
- `the_select_keeps_its_own_card`.
- `touch_lane_and_match_picker`: phones on their side with the touch pad at Menu Size 100, 150 and 200%, with and
  without the Match picker row. Some of these scroll.

## Shots

Not in git: `context/b975a/after/`. Set `HST_MENU=lobby-relay` at `menu_size` 150 and 200, in a scratch
`HST_DATA`, at windows 1280x720, 800x450, 1680x720, 800x800, 2400x600, 1000x1000 and 1920x1080.

In every one the cards keep a row of tiles without scrolling. The real size chain lands smaller than the unit
tests' model, so the scroll did not engage on desktop windows. It engages in the model at 21:9 and 1:1, and on
touch-pad phones.

## Decisions

- Follow the cursor with a kept offset (the smallest move), not free wheel scrolling.
- On the select page, the wheel over a card still scrolls that card's tiles; elsewhere it steps the player's
  cursor. So the strip and Leave are reached from the lobby page (or Back), not by wheel on the select.
- A scroll bar is the scroll's indicator, as in Settings.
- Glossary term "Lobby rows area" added.
- Spec review: it found the touch-lane and Match picker tests missing (added), and that a seat's card taller
  than the area should be followed down to its tiles (fixed). Its claim that a drag on a lobby seat carries the
  card is wrong: card carry is only on the local confirm screen.

## Not verified / not 1:1

- Front-end screen: ours to design, no original to match (PLAN.md).
- No scroll was seen on screen in a real build. No window tried overflowed; the scroll is covered only by tests.
- Touch-pad phone and doubles-cup team line cases were not shot. The team line goes through the same layout
  path, with no dedicated test, since a cup lobby sample wasn't set up.
- Not tried on the user's machine or on a phone.
- The name picker popup isn't clipped or moved with a scrolled card.
