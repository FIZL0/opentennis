# F135b — touch join lines without button art

F135 made open seats say "Tap to join" on touch while the screen has no seat. The other join lines still drew pad
buttons: on a phone the on-screen pad counts as a connected pad, so "Press ✕ to join" showed with a button nobody can
press in the menus.

## What changed

Only when the menus work by taps alone (`title_bar::taps_only`):

- `roster/card.rs`: once the screen sits (keyboard or a pad seated, `touch_seated`), an open card says "Tap to add CPU"
  where a tap adds a computer (the "Add CPU" card; its tap was already wired, `Act::Grid`), and the "✕ Add CPU" line
  under it is gone. Other open cards say "Connect a controller to join" (`touch_join_words`). A computer card's join
  bar says "A controller can join here" with no button.
- `assign.rs` (Controllers): a free seat's role says "Tap to join" where a tap on the card seats 1P's device (it has no
  seat, so the card's tap is already its ✕), else "Controller joins" (`touch_join_role`).
- `home.rs`: the main menu's Local-row picture's next-seat tile says "Connect a controller / to join" with no buttons.
- `options.rs`: Settings' page tabs drop the L1 / R1 glyphs on touch (one line).
- Tests: `roster/touch_join_tests.rs` (5 tests): the decision functions; no button art on the touch roster, Controllers
  and Settings at 19.5:9 and 4:3, while off-touch shows it; the Add CPU card still takes a tap; the join bar draws its ✕
  only off touch.

## Decision

The brief asked for "Tap to join" with a tap that joins on the roster's open cards once 1P sits, the Clubhouse line and
the Controllers line. It was left open, and this differs from its words. One screen is one seat: once the screen holds
a seat, no tap from it can seat a second player, so a "Tap to join" there would be a lie. Where the tap does something
real it says so ("Tap to add CPU" on the roster, "Tap to join" on Controllers while the screen has no seat); elsewhere
the words name the real way in (a controller).

## Checked

`tools/check.sh -p hst main_menu` (865 passed), `touch_join` (5 passed). `HST_TOUCH=1 HST_LEGEND=ps --shot` at 874×402
(19.5:9) and 1024×768 (4:3) of `HST_MENU=chars` (4P open card "Tap to add CPU", COM join bars "A controller can join
here"), roster1, assign, settings and main (`context/f135b/run1`, `run2`). No join buttons, and no L1/R1 on the Settings
tabs.

## Not verified / not 1:1

- The front-end isn't 1:1 with the original (PLAN.md), so nothing was compared against it.
- The Clubhouse's Local-row picture (device tiles) didn't show in the current main menu shot (the tile layout). It is
  changed and unit-checked only, not seen on screen.
- Not tried on a real phone or in a browser. Only `HST_TOUCH=1` desktop shots, with `HST_LEGEND=ps` standing in for a
  connected pad.
- Controllers at 19.5:9: the free card's narrow foot puts the Add COM pill over the role words (already so before, with
  the glyph).
- Other pills keep their key art on touch (Rename's N, Leave's Esc, Start's Options, the Singles/Doubles L3, the bottom
  button legend). Outside this task; filed as a follow-up: B1102.

## Review

Skipped: the diff is under 200 lines and the task has no long-form brief.
