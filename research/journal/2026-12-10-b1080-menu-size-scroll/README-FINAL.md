# B1080 — menu pages cut off at the biggest Menu Size (150 %)

## Problem

- At 150 % Menu Size, Daily ran off the bottom. Tier 5, Play and Leaderboard were cut off on a 19.5:9 phone. At 4:3 it was also clipped, and its side panel was squeezed.
- The Tournament online "Who's playing?" lobby with nobody seated kept huge empty 1P/2P boxes, and they scrolled the Sets/Games row off.
- The sweep also found the Tournament Champion page's road ("Semifinal · Sam 4-2…") running under its buttons.

## Reproduced

Failing tests on the original code:

- `b1080_every_row_shows_whole_at_a_big_menu_size` (daily_challenge/tests_scroll.rs): failed "row 5's tap runs under the legend".
- `b1080_empty_seats_shrink_so_the_setup_fits` (online/lobby_empty_tests.rs): failed "the empty lobby scrolls", with the touch pad's reach set.
- `b1080_champion_road_clears_the_buttons` (tour_champion_tests.rs): the old sizing ends the road at 200, under the buttons at 181 on the phone.

Before/after shots are in `context/b1080/before` and `context/b1080/after` (not in git).

## Fix and decisions

- **Daily** (daily_challenge/draw.rs, new daily_challenge/scroll.rs): the page scrolls to keep the cursor's row in view, with no stored scroll state. Pad, wheel and B1078's touch drag all move the cursor, so all three scroll it. A gold scroll bar shows when the page doesn't fit. Drawn quads and taps are clipped to the page area.
  - While the right panel is at least 200 units wide, the column scrolls side by side with it. The 19.5:9 phone at 150 % gives 233.
  - Narrower (4:3 at 150 %), the column and panel stack and the whole page scrolls.
  - An oversize target (Leaderboard + the panel) lines up by its top.
- **Tournament lobby** (online/lobby_scroll.rs): when no seat is taken yet, the empty seat boxes shrink to the room left, instead of forcing the scroll. Court, umpire, Sets/Games, Mods/Markers and Start now fit.
  - New shot sample `HST_MENU=lobby-cup-empty` (setup.rs, online.rs). This file isn't on the task's file line, but the photo's page is the online lobby with the tour flag.
- **Champion** (tour_screen.rs `champion_fit`): when the box doesn't fit, the "N-player cup" line goes first, then the road splits into two columns.
- **Follow-up B1099 filed**: Gauntlet ladder buttons cover the "Last:" / "Best run" lines at 150 %.
- **Checked fine at 150 %**: Tournament setup and Who's playing (local), standings, Gauntlet setup, Challenge, Mode, Settings, Daily celebration.

## Tests

`hst` filters pass: `b1080_` (3), `daily` (47), `lobby` (75), `tour` (58).

## Not verified / not 1:1

- Not tried on a real phone. Checked only with `--shot` at 874×402 (19.5:9) and 800×600 (4:3), with touch controls on.
- 1:1: none needed. Front-end screens are ours to design.
