# B911: Online menus get the shared top bar (2026-12-04)

The online lobby (and the online select, the same screen) had its own "Back / Online lobby" header from B819; Find
a lobby and Join by code already wore the shared top bar. The
Clubhouse zoom morphs a tile into a page's title tab, so the lobby had no tab to morph into and the zoom snapped.
Now it uses the shared top bar (`title_bar.rs` band and title tab), like the other look pages.

## Reproduced on main
New test `online_pages_have_the_shared_top_bar` (`crates/hst/src/play/main_menu/online/title_tab_tests.rs`) failed on
main: the online lobby (with a room) and the online select (same screen via `roster::chars`) drew no title band and no
tab (`(false, false)` at 4:3). Find a lobby and Join by code already used `title_bar`; only the lobby and online select
used `frame::back_and_title`. The zoom's own tab finder (`slide/zoom.rs` split, exposed for tests as `slide::tab_of`)
found no tab there.

## Change
- `roster::chars`' online path calls `online::top` (`online/draw.rs`): `title_bar("Online lobby")` on the Online blue
  band. No who's-playing chip (the lobby had none before either). A tap on the tab is Back, replacing the back pill.
- The lobby's top-bar buttons (`Menu::lobby_bar` in `online/lobby.rs`) sit under the band, right of the tab. The room
  is kept for the longest tab word at 180 units ("Online lobby", "Find a lobby", "Join by code"). The code pill's
  minimum width drops from 150 to 100 mockup px so it fits at 4:3 for a host.
- The online top bar is 12 mockup px taller (72, like the other look pages). The relay notice band now sits under the
  top bar, not above it (`online::top_h` used by `Menu::columns` and `lobby_foot`).
- The online tab no longer shows a contest's long title (e.g. "Gauntlet - pick your player"); the top bar's mode pill
  names the mode.

## Tests
- `title_tab_tests`, 2 tests: the top bar on lobby, select, find and code at 4:3, 16:9 and 21:9, found by the zoom's tab
  finder; the tab clears the buttons for host and guest at 4:3, 16:9, 21:9 and 9:16, with each label, and the relay band
  and columns below.
- `back_pill_tests` updated to the tab.
- `tools/check.sh -p hst main_menu`: 635 passed. `online`: 140 passed.
- After shots (release build, `HST_MENU=lobby`, lobby-relay, lobbies, code, at 1440x1080, 1280x720, 1680x720) are in
  `context/b911/after/` (not in git). Band and tab on every page, buttons right of the tab, relay band under the bar.

## Not verified / not 1:1
1. The zoom in and out was checked through the zoom's own tab finder on the real lobby frame. It was not watched live
   by eye in a running build mid-zoom (no `HST_SLIDE_SLOW` shots taken).
2. At 4:3 the host's code pill is narrow: its caption and code shrink, and it can show only the relay chip
   ("Relay: connecting...") until the relay is up.
3. Menus are ours to design (PLAN.md), so there is no comparison with the original game.
