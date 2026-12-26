# F154b: compact player cards on the character select, so more characters show at once

## Report

The top of each player's card on the character select took a lot of height. F154b makes it shorter, so the grid of faces gets more room. The online lobby's own picking card gets the same top.

In mockup pixels (720 lines), the top row goes from 147 to 108 px, or to 88 px on wide cards. Padding goes from 10 to 8 px, the row gap from 8 to 6 px, and the stat rows to 15 px at most (they were 19). With the seat header, the part above the grid goes from 215 to 158 px on medium and narrow cards (57 px less), and to 138 px on wide cards (77 px less). Against the select before F154, the header was 50 px. F154a's slimmer header saves 14 px of that.

This builds on F154a. The seat header stays one line. The play style and the skill tier stay on the portrait.

## Choice

Wide cards (440 px or more) are used for one or two players at 16:9 and 4:3, and for four players in a tall portrait window, where they stand two by two. Three zones run across the card:

- the picture, with its play style and tier strip;
- the name, with the Costume and Hand pills one above the other;
- five stat meters at the right end.

Medium cards (four players at 16:9) and narrow cards (four players at 4:3) stack beside the picture: the name, then both pills on one line, then the stats. Where the full stat names do not fit, the short names are used: Serv, Strk, Vol, Imp, Foot. There is no extra control row.

Style words are short where the longest play style and tier do not fit side by side: All-round, Baseline, Net, Big Server. The choice is made from the longest pair, so cards of one size read alike. Wide cards at 16:9 and large locked-in cards have room for the full words (Net Player).

This differs from K97's picture on purpose. K97 draws the play style beside or under the name. The person's note on K35 says it sits with the tier on the picture, never beside the name. So the name stands alone.

The pills keep their key icons at every width. The bottom legend does not list those keys.

Online lobby: the shorter cards let bigger Menu Sizes fit. The fit (`lobby_scale.rs`, `SPARE`, 16 px) now keeps some height back. Without it, an empty lobby with the touch pad held would scroll (B1080).

Tried and dropped: slightly larger grade letters on the stat rows. They ran into each other.

## Code

- `crates/hst/src/play/main_menu/roster.rs`: the card sizes, `Columns.wide`, `Parts.stats` and `parts()`.
- `crates/hst/src/play/main_menu/roster/pills.rs`: the stacked pills for wide cards.
- `crates/hst/src/play/main_menu/roster/stats.rs`: the tight stat rows and the short names. The big stat rows are unchanged.
- `crates/hst/src/play/main_menu/roster/tier.rs`: the short style words, and the two bands side by side or stacked.
- `crates/hst/src/play/main_menu/roster/touch_band.rs`: the costume arrows stay inside the card.
- `crates/hst/src/play/main_menu/online/lobby_scale.rs`: the `SPARE` height kept back in the fit.
- `crates/hst/src/play/main_menu/roster/fit.rs`: no change needed.

## Reproduction (tests)

New tests in `roster/tests.rs`:

- `the_top_band_is_compact_at_every_card_width`
- `the_pills_stay_in_their_box`

Existing tests adjusted, because more now fits:

- `confirm.rs` and `look_settings.rs` try Menu Size 2.0.
- `layout.rs` allows a two-line scroll when the first line is a heading.
- `touch_band_tests.rs` counts rows of faces, not headings.
- `list_pull_tests.rs` drags the lobby a shorter way, since there is less to scroll.
- `drag_tests.rs` starts its second drag on the tile.

Results:

- `tools/check.sh -p hst roster`: TESTS PASSED, 70 tests.
- `tools/check.sh -p hst main_menu`: TESTS PASSED, 962 tests.

## Looked at by eye

Screenshots are in `context/f154b/run1` to `context/f154b/run3` (scratch, not committed). The final build is run4 (2 players, 16:9 and 4:3). The builds before it
differ in the wide cards' picture width, the style words and the grade letter size. Checked in run3 and run4:

- 2 players, 16:9 and 4:3.
- 4 players, 16:9.
- 4 players, 4:3.
- 4 players, portrait 600x900.

Checked in run1 and run2 only:

- 1 player.
- The online lobby.
- Computer players.
- A phone-sized touch window.

## Not verified / not 1:1

- No real phone was used.
- The touch player's own card, with a character picked, was checked by tests only. The shot had its list scrolled.
- Big Server and mod characters were not looked at on the new cards.
- Not compared to the original game. The select is our own menu design.
- Not a fault: at 4:3, portrait and phone the shots show "Random Court" and the umpire's "Random" cut in the settings bar.
  Long names slide along there by design, and a still shot catches them part way.

## Review

A fresh reviewer read the diff against the task. Fixed:

- Wide cards at 16:9 said "Net" with room for "Net Player": the picture is wider now and the full words fit.
- The new height test measured from the old 50 px header. It now measures from F154a's 36 px one: at least 40 px gained.
- The scroll test allows a second line only where the first is a heading.
- A test now checks that on a four-card phone the `>` button's tap stays clear of the Hand pill. It can reach over the
  costume pill's end, which takes no taps of its own there. F154c replaces these buttons.

Kept: the play style on the picture instead of the middle zone (the person's K35 note), and the lobby's `SPARE` (without
it the shorter cards break B1080).
