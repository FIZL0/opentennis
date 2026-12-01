# K10 Rework offline and online play menus into one (concept, round 2)

## What

Concept task. No product code changed.

Round 2 redraws the concept page https://claude.ai/artifact/3LLqwNKAysU24Cg5RV86jQ (same URL, version 2) after the person's changes:

- The Clubhouse home screen is the hub. There is no separate Play screen.
- Mode tiles Match, Tournament, Challenge, Gauntlet and Daily replace Play and Online.
- A "who's playing" switch (Just me / Friends here / Online) changes what each tile does.
- "Friends here" on Challenge, Gauntlet and Daily means co-op against the computer. No "Team up" name.
- Continue and Rematch stay first when something can be resumed. Continue still resumes a saved tournament (B803).
- Mods, Settings and Extras become a smaller row of pills.
- F47's zoom is shown playing from the new tiles (option C: the tile shrinks into the title tab, and the top bar wipes in the tile colour).
- Controller: L1/R1 like the Settings tabs, and up from the top tile. Touch: tap. Layouts: 21:9, 16:9, 4:3 and phone portrait.

## Options on the page

- **A (recommended):** the switch is a three-part pill above today's two columns of tiles. The card stays. This redraws the least and keeps the approved Clubhouse look and F47 zoom.
- **B:** the switch is Settings-style tabs in the home's title band, with five tall tiles in a row. Roomiest, but it redraws the home and weakens the zoom's band wipe.
- **C:** the player card becomes "Who's playing". A second pad joining flips it to Friends here, and △ goes to Online. Implicit and awkward on touch-only phones.

## Everywhere

- Online adds "Find a lobby" and "Join by code" as small pills.
- Name and Relay move to Settings › Online & Mods.
- Game Selection, the Online list and the Team up pop-up go.
- The opened page names the who in a chip on its title band.

## Build steps (proposed)

1. Local co-op seat in Challenge, Gauntlet and Daily, reachable from today's menus.
2. The home switch and new tiles, removing Game Selection, the Online list and the pop-up.

## Sources

- Home tile code: `crates/hst/src/play/main_menu/clubhouse.rs` (lay, name, tagline, hue) and `home.rs` (Row, main_rows).
- L1/R1 tab convention: `options.rs`.
- F47 zoom frames: `context/f47/run3` (Challenge tile).
- Home "before" screenshot: reused from round 1.

## Publishing note

agent-runner publish-page's one-shot claude.ai publish refused the page with inline (base64) images. The page was published with the Artifact tool onto the existing concept artifact, with images as separate files. The run page's copy is `context/notes/concepts/K10.html`.

## Not verified / not 1:1

- Mocks are hand-drawn HTML in the Clubhouse style, not game renders. Tile sizes, the switch's look and the phone layout are sketches, not measured against `lay()`.
- The zoom strip for the new tiles is a three-frame sketch. The real frames shown are F47's, as built from today's Challenge tile.
- No fresh game screenshots this round. The home "before" is round 1's crop, and the F47 frames are from F47's own run.
- Fonts in the mock fall back if Google Fonts don't load.
- Local co-op in Challenge, Gauntlet and Daily is described from the round-1 reading of the code, not re-checked this round.
