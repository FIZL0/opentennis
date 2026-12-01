# K10 Rework offline and online play menus into one (concept, round 3)

## What

Concept task. No product code changed. Waiting on the person's pick between Option 1 and Option 2 below.

Round 3 redraws the concept page https://claude.ai/artifact/3LLqwNKAysU24Cg5RV86jQ (same URL, version 3) after the person's request on round 2: "Revise the new Play menu: drop the card on the right side, and give the tiles more padding like the previous Play menu had."

- Revises round 2's Option A only (the switch pill over the tiles).
- "Previous Play menu" is read as today's Clubhouse home with the Play tile: tiles are 170 x 60 units with a 10-unit gap and two-line taglines (`clubhouse.rs` TILE_W and GAP, `clubhouse/layout.rs` lay()).
- No player card on home.
- Mods, Settings, Extras and Quit become one small row of pills at the top right, so the tiles get the whole height under the switch.
- Unchanged from round 2: the switch (Just me / Friends here / Online), the five mode tiles (Match, Tournament, Challenge, Gauntlet, Daily), Continue and Rematch first, Continue resumes a saved tournament (B803), F47's zoom (option C) and the who's-playing table.

## Options on the page

- **Option 1 (recommended):** today's two columns at today's tile size and gaps, centred where the tiles and card used to share the width. Daily spans both columns.
  - 21:9: the same block, centred.
  - 4:3: two columns fill the width. Online's "Find a lobby" and "Join by code" sit under the tiles.
  - Phone held up: one column that scrolls.
  - Why: exactly today's padding, the same grid and D-pad moves at every window, least layout work.
  - Trade-off: four rows with Continue and Rematch, so a short window drops the taglines first, as today.
- **Option 2:** three columns with taller tiles. Continue and Rematch are two wide tiles on row 1, and the modes sit three over two.
  - Roomiest at 16:9 and wider.
  - A new uneven grid that falls back to two columns at 4:3, so arrows land differently by window.

## Everywhere

- Online adds "Find a lobby" and "Join by code" as small pills.
- Name and Relay move to Settings › Online & Mods.
- Game Selection, the Online list and the Team up pop-up go.
- The opened page names the who in a chip on its title band.

## Build steps (proposed)

Unchanged from round 2, whichever option is picked:

1. Local co-op seat in Challenge, Gauntlet and Daily, reachable from today's menus.
2. The home switch and new tiles, removing Game Selection, the Online list and the pop-up.

Files for the build: `clubhouse/layout.rs` (lay drops the card, gains the switch row and the pill row), `clubhouse/player_card.rs` (no longer drawn on home), `clubhouse/tiles.rs`, `clubhouse.rs`, `main_menu.rs`, `online.rs`, `online/team.rs`.

## Sources

- Home tile code: `crates/hst/src/play/main_menu/clubhouse.rs` (TILE_W, GAP, lay, name, tagline, hue) and `clubhouse/layout.rs` (lay()).
- Home tile code, earlier pass: `home.rs` (Row, main_rows).
- L1/R1 tab convention: `options.rs`.
- F47 zoom frames: `context/f47/run3` (Challenge tile).
- Home "before" screenshot: round 1's crop of today's home.

## Publishing note

Published with the Artifact tool onto the existing concept artifact (version 3), with images as separate files. `zoom-today.jpg` is dropped; `now-main.jpg` is kept. The run page gets a copy with the image inlined.

## Not verified / not 1:1

- Mocks are hand-drawn HTML in the Clubhouse style, not game renders.
- Option 1's sizes follow today's layout constants but are not measured renders. The top-right pill row and the phone layout are sketches.
- No fresh game screenshots this round. The "before" is round 1's crop of today's home, plus round 2's mock.
- Fonts fall back if Google Fonts don't load.
- Local co-op in Challenge, Gauntlet and Daily is described from the round-1 reading, not re-checked.
