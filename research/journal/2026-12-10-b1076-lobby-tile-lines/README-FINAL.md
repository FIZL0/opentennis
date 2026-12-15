# B1076: lobby tile online lines fit beside the icon

Goal: a Find a lobby tile's online lines fit on one line beside the tile icon at desktop and phone sizes.

## Reproduced

F131's journal only guessed that the lines could wrap. Measuring it:

- With F131's seven screens and Menu Sizes 100/113/130%, the narrowest tagline room was 118 menu px. "Looking for open lobbies..." (117.9 px) and "No open lobbies right now" (115 px) just fit.
- A sweep of windows from 300x300 to 4000x2400 at Menu Sizes 50–150% (the real settings range: Auto, 50..150%), with and without the touch pad, found a near-4:3 window (e.g. 1225x956) at 150% with the touch pad. There the room was only 104 px, so both lines were too wide.

New test `lobby_count_lines_fit_beside_the_icon` in `crates/hst/src/play/main_menu/clubhouse/tests_find_kept.rs` failed on main:

- "Looking for open lobbies..." (118 px) in 104
- "No open lobbies right now" (115 px) in 104

## Fix

`crates/hst/src/play/main_menu/clubhouse/lobby_count.rs`:

- "Looking for open lobbies..." is now "Looking for lobbies..." (94 px).
- "No open lobbies right now" is now "None open right now" (91 px).
- "N open now" is unchanged (100 open now = 61 px).

The new test passes with about 10 px to spare.

## Test placement

The brief suggested putting the check in `clubhouse/tests.rs` as `taglines_fit_beside_their_icons`. It lives in `tests_find_kept.rs` instead, because `tests.rs` is not on this task's file list and other tasks edit it. The test checks every tile box with Find a lobby's parts, one line each, across F131's screens and the sweep.

## Not verified / not 1:1

- No screenshot of the live game was taken. The test measures with the same glyph widths the tile draws with.
- The front-end is ours to design, so there is no original to match.
