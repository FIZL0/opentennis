# F53 — one play menu (concept K10, option 1)

## Task

F53 builds option 1 of concept K10 (approved 2026-12-01; see
`research/journal/2026-12-01-k10-one-play-menu/README-READY.md`): one play menu for offline and online play.

## What landed

- **Home** (`crates/hst/src/play/main_menu/clubhouse.rs`, new `clubhouse/switch.rs`, `clubhouse/layout.rs`,
  `clubhouse/tiles.rs`): the player card is gone. Under the "Title Screen" tab row sits a who's-playing switch
  (Just me / Friends here / Online). The chosen part is yellow with a gold ring, the others grey-purple. L1/R1
  key caps sit beside it where they fit.
- **Switch controls**: L1/R1 flip it from anywhere on home. ↑ from the top tiles reaches it, ←→ on it move along
  it, a tap on a part picks it. ✕ on the switch does nothing, so the legend drops "Choose" there.
- **Mode tiles**: five tiles, laid out row by row, two across and centred. Each is 170×60 with a 10 px gap and a
  two-line tagline. Order: Match, Tournament, Challenge, Gauntlet, Daily. Daily spans both columns as the odd last
  tile. Continue and Rematch come first when there is one. Update tiles follow the five.
- **Pills**: Mods, Settings, Extras and Quit sit top right. They drop onto their own line under the tab when they
  don't fit beside it.
- **Online pills**: with Online on the switch, Find a lobby, Join by code and a "Name & Relay" pill sit under the
  tiles.
- **Header**: pads, disc and version moved to the foot right.
- Menu background and the F47 zoom are unchanged.

## Routing

Code: `club_open` in `clubhouse.rs`, `club_online` in `online.rs`, `team_host` in `online/team.rs`.

- **Just me / Friends here**: Match opens the Singles/Doubles/Tournament Mode page. Tournament opens its cup setup.
  Challenge and Gauntlet open their pages. Daily opens the day's page.
- **Online**: Match starts a quick singles match. Tournament opens a hosted lobby on Tournament.
  Challenge, Gauntlet and Daily open a hosted lobby teaming up in that mode, which is what the old Team up pop-up
  did. Find a lobby and Join by code work as named.
- The newer-version popup still comes first, once, for online tiles. Its Play anyway opens the tile.
- Leaving a lobby or select, Join by code, or the Daily page opened from home now returns to home on that tile
  (`Club::came`), not to the old Online list.
- The reload-mods question also guards the new ways into a match.

## Who's-playing chip

A page opened from a mode tile shows who is playing in a white pill with dark text, right of its B810 title tab
(`title_bar::chipped`, wrapped in `render.rs`). The top-bar pills shift right to clear it. Flipping the switch has
no zoom.

## Layout

- Fits every aspect ratio and Menu Size 1 to 1.5. The test `the_layout_fits_every_view` covers this.
- On a short, wide view with every tile up, tiles go three across, narrower, and names shrink to fit.

## Checks

- Checked by eye with `--shot`: home with Just me and with Online, the Gauntlet page with the "Just me" chip, the
  Match page with "Friends here", and a 720×1280 portrait window. Screenshots are in `context/f53/run1/` (not
  committed).
- `hst` tests pass (524). New tests: `clubhouse` `arrows_walk_the_tiles_and_reach_the_switch`,
  `online_tiles_open_lobbies_and_come_home`, `solo_tournament_and_daily`, `the_layout_fits_every_view` (rewritten);
  `switch.rs` `the_switch_steps_and_stops_at_its_ends`, `online_brings_its_pills_and_keeps_the_hover`,
  `only_mode_pages_wear_the_chip`.

## Follow-ups

- F54: Friends here co-op on Challenge, Gauntlet and Daily (player 2 in the partner's seat).
- F55: move Name and Relay into Settings › Online & Mods, then drop the old Online list, the Team up pop-up, the
  Mode page's Tournament row, and the Name & Relay pill.

## Not verified / not 1:1

- Friends here only changes the taglines and the chip for Match and Tournament. Pads are still picked on the select.
  Challenge, Gauntlet and Daily with Friends here open the solo pages (F54).
- The old Online list is still reachable through the Name & Relay pill until F55.
- The Mode page still lists Tournament, although home has its own tile (F55).
- A phone layout squeezes rather than scrolls. On the shortest views, tiles drop to name only.
- Online flows were tested in unit tests only, not against a live relay.
- This is a front-end screen, so no PCSX2 comparison is needed. PLAN says menus are ours to design.
