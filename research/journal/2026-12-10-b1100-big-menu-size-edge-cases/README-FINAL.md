# B1100: Big Menu Size edge cases left by B1080

Two edge cases the B1080 fixes missed, both only at large Menu Size on short or odd-shaped windows.

1. **Empty online Tournament lobby never scrolled.** With the shrunk empty seat boxes still too tall for the
   rows area, the lobby skipped the scroll anyway, because an all-empty lobby was treated as always fitting.
2. **Daily page stacked panel could run past the page.** The panel had a 120-unit height floor, which on very
   short windows pushed it below the page foot.

## Reproduced (before, on the branch-point code)

Logs (git-ignored): `context/b1100/before.log`, `context/b1100/daily-before.log`.

- New test `b1100_an_empty_lobby_skips_the_scroll_only_where_its_setup_fits`
  (`crates/hst/src/play/main_menu/online/lobby_empty_tests.rs`). Empty 2- and 4-seat cup lobbies, relay notice
  band up, touch pad on a phone or tablet on its side with large Safe Area insets (device insets plus about
  20 % a side), Menu Size 100-200 %, laid out on the touch grid directly as the B975a touch test does.
  Before: 852x393 with notch insets at 125 % gave "no scroll, empty boxes shrink to 24.7 units". At 150-200 %
  the boxes went negative (down to about -213) with no scroll.
- New test `b1100_the_stacked_panel_shows_whole_on_a_short_window`
  (`crates/hst/src/play/main_menu/daily_challenge/tests_scroll.rs`). 4:3 at Menu Size 175 %: page height 184,
  but 204 is needed for the Leaderboard row, run line, gap and 120 panel. The panel's name line was cut at the
  page foot (324..330 instead of 16 tall).

## Fix

- `lobby_scroll.rs`: new `EMPTY_MIN`, the least height of an empty seat's box: seat number plus two lines of
  words at full size, with gaps and padding, = 2*6 + 2*8 + 17 + 17*2.3 = 84.1 units. New `empty_short`: an
  all-empty lobby now scrolls by the empty boxes' shortfall (doubled for two rows of two) instead of never
  scrolling. It still does not scroll where they fit. B1080's test is unchanged and passes.
- `daily_challenge/draw.rs`: the stacked panel's height is now `min(300, room under the run line)`, with no
  120 floor past that room.

## Results

After: both new tests pass (`context/b1100/after.log`, `context/b1100/daily-after.log`). All 76 lobby tests and
all 40 daily_challenge tests pass.

## Decisions

- Empty-box least height = seat number plus two lines of words (the "Waiting for a player" wrap) at full size.
- On a too-short window the Daily panel shrinks rather than pushing the Leaderboard row off the page, because
  B1080's test requires the chosen row to stay on view.

## Not verified / not 1:1

- Front-end layout with no original to match (PLAN: menus are ours), so no proof beyond the tests.
- Through the full window path, the touch pad lane's Menu Size step-down (`pad_lane` scale) already brings the
  tested phones to a size where the empty boxes fit. The lobby bug shows in the layout at the chosen size (the
  model the existing lobby scroll tests use), not on the specific devices run through the whole fit path.
- The Daily floor only matters above the 150 % Menu Size the setting offers (175 % in the test). There the
  shrunk panel's leaderboard text may crowd between header and name line. Not checked by eye.
- No live screenshots taken (unattended run).
