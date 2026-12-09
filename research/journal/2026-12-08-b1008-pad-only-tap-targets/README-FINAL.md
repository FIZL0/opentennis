# B1008: mouse and tap targets for pad-only actions

Some actions were only reachable with a pad button: a phone user could not tap them and a desktop mouse had no target.
B1008 gives each one a pill or tap area, the same way the other menus do (B221).

## What changed

- `crates/hst/src/play/main_menu/pad_pills.rs` (new): builds pills from a screen's own key-legend entries (△ Card,
  □ Page, Select Hand, Start Name). Each pill uses the legend's words and sends that button's press, and shows only
  while the button does something. `band()` puts a right-aligned row at the top right of a framed screen's view,
  clear of the title tab. Words shrink to 3/4 when space is short, and the leftmost pills drop if still too narrow.
- Controllers (`assign.rs`): a yellow Start pill ("Done" when opened from pause) in the top bar. On a seat card's foot,
  "Add COM" on a seat a COM can take, or "Open Seat" / "To COM" for paused drop-in. Each is a Row(seat, △) act: it
  focuses that card, then presses △.
- Character select (`roster.rs`): a tap area over the favorite-star corner of the tile under the pointer device's
  cursor (not for ready tiles or Random). A tap there is △, which toggles the favorite. A faint star shows there while
  the mouse is in use and the tile is not a favorite yet.
- Gauntlet (Characters, Singles / Doubles, Open to online), challenge list (Open to online, Friends here), tournament
  standings (Not here?, Standings / Bracket) and Continue (Delete): top-band pills.
- Umpire picker: a "Hear voice" pill at the panel header's right when the umpire has a voice.
- Replay prompt (`crates/hst-play/src/play/instant_replay/hints.rs`): a new `tap` system runs after `read_input`. A left
  click inside a shown chip latches that chip's button into Pads, as the keyboard or pad would: Replay → □
  (serve latch), Skip → ○ (SLICE shot kind 1), Change Camera → △ (LOB kind 3). The slot is the keyboard's seat if
  human, else the first human seat. It is presentation input only; it touches the sim only through what pressing the
  button does.

## Tests

- `crates/hst/src/play/main_menu/pad_pills_tests.rs`: 7 pointer tests, one per screen. Each finds the hit, checks that
  nothing covers it, checks that a tap equals pressing the button (same menu state; the effects end with the button's),
  and checks that it does something.
- `hints.rs` test `a_tapped_chip_is_its_button`: chip hit test, latch kinds and slot choice.
- Before the change all 7 pointer tests failed with "no tap target for … on <Screen>" (`context/b1008/before-tests.txt`).
  After: 7/7 pass; `hst` main_menu 785 tests pass; `hst-play` instant_replay 17 pass; clippy clean.

## Snag

The band first clamped the view top to 0, which put the pills mid-screen in portrait. A Sides-anchored attempt then
broke at Menu Size above 100% (caught by `challenge_screen_panel_on_every_shape`). The final version anchors Centre
coordinates at the view's own top-right, which sits at the window's edges.

## Screenshots

Not in the journal. Before: `context/b1008/before/`. After: `context/b1008/after/` (16:9 set, portrait
`tall-row.jpg` at 600×900, 21:9 `tour-wide.png`).

## Not verified / not 1:1

- The replay chips' click is tested by running the `tap` system on a small world (window, chips, a click) and by the
  pure helpers. No live click in a running match was done.
- The chips take the mouse only (review: on a phone the touch pad's face buttons may lie under them, so a finger tap
  could latch twice; the touch pad's labelled buttons already do these on a phone).
- Challenge's □ pill (Friends here) is tested only when the sample's list offers it.
- The menus are not 1:1 to the original by design: the front end is ours. The pills are our own design.
- TAB clearance (240 units) is approximate for the widest title tab.
