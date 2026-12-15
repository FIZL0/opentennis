# B1116 — submenu switches keep one top bar

## Bug (reproduced)
On a phone (874x402, touch), home → Match tile → Singles/Doubles page → pick Singles: the Match page wears the shared title band with the "Match" tab and "Local" chip, but the character select had its own different top bar ("< Back  Choose your player" words, no band or tab, a different height). During the slide one frame showed a bare wall with no bar at all, then the other bar faded in with the cards. So the bar resized and the animation jumped. Before capture: context/b1116/before4/ (frames 6–12). The new test `slide::tests_submenu::match_singles_doubles_keep_the_bar`, run on main's code, fails at frame 8 of the Singles switch with an empty top bar (context/b1116/test-on-main.txt).

## Fix
- The local character select (Match, and the Gauntlet / Challenge / Daily / Tournament picks, and the Ready-to-play confirm, which is the same page) now draws the same shared title band and tab as the page before it (new `roster/local_top.rs`). The tab reads the Clubhouse tile's name in its colour, or the page's own title. Its Settings and Singles/Doubles pills sit under the band right of the tab and chip, in a row as tall as the old top bar, so the cards keep their room. The old Back pill went; the tab is Back (with its "<" arrow off touch, the touch Back button on touch), as on the Match page.
- The slide carries the tile's name and colour from a tile's first page to the select and back (`slide.rs` `submenu`), so the tab doesn't flip to another word or colour mid-slide. `zoom::recolour` also finds a band dropped under the touch pad's shoulder row.
- Match's Singles/Doubles page drops its band under the touch pad's shoulder row as the select does, so both bars match on a phone.
- The tab's Back tap area on the select stops where the pills start, so a finger in a pill's tap ring gets the pill.

## Check
- `slide::tests_submenu::match_singles_doubles_keep_the_bar`: every frame of Match page → Singles and → Doubles, and of ○ taking 1P off its seat, shows the identical top bar (band, tab, words, chip), on a desktop window and a phone with the touch pad.
- `slide::tests_submenu::the_pills_clear_the_chip`: the select's pills start past the tab's chip, at several phone Menu Sizes and on desktop.
- Updated tests: roster pad_tests (Back is now the tab), settings_pill select test (pill no longer has to be in the left half: on a 4:3 tablet it now sits past the middle, right of the tab), tabs B426 heading test (searches a few tall phone shapes for a fitting height).
- After capture, same command: context/b1116/after2/ (frames 13–26): band, tab and chip fixed on every frame, the page cross-fades under them.
- tools/check.sh -p hst: 996 tests pass.

## Screens reviewed
- Match: fixed (above).
- Gauntlet, Challenge, Daily, Tournament pick → select: same code path as Match (shared band, carried tile name and colour); covered by code, not by their own test or shot.
- Online mode menu and lobby: already wore the shared band (B911/B952); not changed.
- Settings tabs: switch in place with no slide; no jump seen; not changed.
- Clubhouse home → tile page: B1115's zoom; not changed.

## Not verified / not 1:1
- Phone --shot sequences were taken only for Match → Singles; Doubles, Gauntlet, Challenge, Daily, Tournament and Online mode-menu switches were not shot.
- Back from the select still goes home (B331), not to the Match page; that slide is a zoom back into the tile, not a submenu switch.
- The front-end is ours to design (PLAN.md), so nothing here is compared with the original.
