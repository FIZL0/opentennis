# B1099 — Gauntlet ladder card under its buttons at big Menu Sizes

## Problem

- At Menu Size 120 %–150 % (B1080's sweep found it at 150 %), the Gauntlet Ladder page (a run in progress) kept its two player cards at full height. The lines under them (wins so far, rules, "Last: beat …", climb, "Best run") ran under the Play match / Give up run buttons and the legend.
- Seen at 19.5:9, 16:9 and 4:3.
- At 4:3 / 150 %, even zero-height player cards leave too little room for a doubles run with rules (team line + 5 lines), so fitting alone can't work.

## Reproduced

- New test `b1099_ladder_lines_clear_the_buttons_at_every_menu_size` (gauntlet/tests_ladder_fit.rs): 4 window shapes (19.5:9, 16:9, 4:3, 9:19.5) × Menu Size 50/100/120/130/150 % × singles/doubles, with and without rules.
- On the old code 33 cases failed ("a letter … runs under the button"), all at 120 % and up on the three landscape shapes.
- Before/after `--shot` captures (settings menu_size = 150): context/b1099/before and context/b1099/after (43.png 960×720 singles, 43d.png 4:3 doubles+rules, phone.png 1300×600 doubles+rules). Not in git.

## Fix and decisions

- Chose scroll over fit, since fit is impossible at 4:3 / 150 %.
- Scroll only where the card's content doesn't fit: the players, team line and lines scroll inside the card, cut under the card's heading, with a thin gold scroll bar on the card's right edge.
- Nothing changes where it fits (all sizes up to ~110 %).
- No stored scroll state. It follows the cursor, as B1080's Daily page does:
  - Cursor on Play match / Give up run (the default): the bottom shows, every line down to Best run.
  - Cursor on your card (singles) or the "You: … - tap to change" team line (doubles): that row is brought into view.
  - Pad, wheel and touch drag all move the cursor, so all three scroll it.
- Reused B1080's Daily scroll helpers, made reachable from the Gauntlet (visibility only, no behaviour change).
- The test also checks:
  - Best run's last letter is drawn whole (not cut) with the cursor on Play.
  - Your card's / team line's tap is whole and clear of the buttons with the cursor on it.

## Tests

- `hst` filters pass: `b1099` (1), `gauntlet` (63), `daily` (47).

## Not verified / not 1:1

- Not tried on a real phone or with a real finger drag. Checked with the unit test and `--shot` at 960×720 and 1300×600 only.
- When scrolled, a clipped 3D player preview draws the character shrunk into the cut box rather than cropped (same as the Daily page's scroll). A few pixels of the stats row can peek under the heading. Looks fine by eye; left as is.
- 1:1: none needed. Front-end screens are ours to design.
