# B825 — Online Tournament opens the cup's Who's playing? page

## What changed

With the who's-playing switch on Online, the Tournament tile (and the list menu's Host Tournament) still opened a doubles lobby flagged as a tournament. It now lands on the offline Tournament setup page instead of the lobby's select.

- The page shows the lobby's code pill and relay chip next to "Who's playing?".
- A status line says "Friends who join with the code are added. Draw when everyone's in." for the host, or "Waiting for <host> to draw." for a guest. A lobby status message replaces it when there is one.
- The host is entrant 1 under their lobby name.
- Each guest who joins is added by lobby name ("Player N" if unnamed) and is removed when they leave.
- The host can still type extra names and change Draw Size and Courts.
- The host's Draw starts the cup through the existing online cup code, and both machines reach the Standings.
- Back leaves the lobby, with the usual leave prompt when others are in, and returns to the tile.
- A guest who joins a Tournament lobby sees the same page read-only: no cursor, only the names, and Back leaves.
- If the host's mode pill switches the lobby to Singles or Doubles, both machines go back to the lobby screen.

Code:
- `crates/hst/src/play/main_menu/online/cup.rs`: the new page logic and tests.
- `tour.rs` and `tour_screen.rs`: the page.
- One call each in `online.rs` and `setup.rs`: the HST_MENU shots `tour-online` and `tour-online-guest`.

Three older tests in `online.rs` that expected the Tournament tile to land on the select were moved to a plain Doubles lobby, or now expect the Tournament page.

## Checks

- New tests in `online/cup.rs`:
  - `tile_opens_the_setup_page_with_the_code`: the code pill is drawn at 4:3 and wide.
  - `a_joined_guest_is_an_entrant_on_both_machines`.
  - `draw_reaches_the_standings_on_both`.
  - `back_leaves_the_lobby`.
- `tools/check.sh -p hst main_menu`: 630 tests pass.
- Shots of the host and guest pages at 1280×720 and 960×720 are in `context/b825/` (not committed). They look right.

## Not verified / not 1:1

- Guests see only the people in the lobby, not names the host typed or the rules rows (Draw Size, Courts). The lobby has no way to send the host's setup until the draw: the cup text can't carry it because a non-empty cup closes the lobby to joins. A follow-up task is filed.
- Not tried live between two machines; only the two-menu tests.
- If a guest is still on the page and the host's mode pill moves the lobby back to Tournament while the host sits in the lobby screen, the guest sees the page while the host doesn't. This is minor and accepted.
- At 16:9 the page sits in the left part of the screen. The offline setup page lays out the same way, so this is not new here.
- Tapping the code pill on this page doesn't copy the invite link the way the lobby's does.
