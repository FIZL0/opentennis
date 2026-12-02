# B815 — main menu: Back lands on the tile that opened the page; a tile is always highlighted; no Title Screen tab

## What was wrong

- Most pages' Back already put the cursor on their own tile, but some deeper ways home picked a fixed row.
  The user's case: Tournament with a cup under way opens its Standings. Back → "Quit the cup?" → Save & quit
  came home on Match. The tournament code sets Match in several places (Save and Drop from the quit pop-up,
  the Champion page, the old Mode list).
- "No highlighted tile": the chosen tile did have a highlight, but a faint one, a thin half-transparent gold
  halo and a gold border. On Tournament's own gold colour it was invisible, and it was easy to miss on the
  others. Shots showed the cursor really was on the first tile (Match) on arrival from the title screen; it
  just wasn't visible enough.

## What changed

- Generic fix in the Clubhouse (`clubhouse.rs`: `club_chose` / `club_return`). Choosing ✕ on a home row
  remembers that row. Once the menu has left home and comes back, the cursor is put on that row, whatever
  row the page chose. This runs after every step and every frame (`step_sys.rs`).
  - Back to the title screen forgets the row, so arriving from the title lands on the first tile.
  - Moving off the row without leaving (a pop-up over home) forgets it.
  - Continue and Rematch are left alone. Back from their match still lands on Match (B440, the user's
    earlier decision).
- The chosen tile's rim is now solid: a dark outline, a white edge, a gold band, 7 units wide, full opacity.
  It still breathes.
- The "< Title Screen" tab at the top left of the main menu is removed. Back and right-click still go to the
  title screen. The pills keep their place.

## Checks

- New tests in `crates/hst/src/play/main_menu/clubhouse/tests_back.rs`:
  - one per tile: Match, Tournament, Challenge, Gauntlet, Daily (Just me; Match and Tournament also Friends
    here), Continue, and the Mods / Settings / Extras pills;
  - with Online on the switch, every mode tile plus Find a lobby and Join by code;
  - the user's saved-cup case (fails without the fix: came home on Match);
  - a page that chooses another row is overridden;
  - from the title, the first tile;
  - on arrival the first tile is drawn inside the solid white-edged rim, the others without (fails on the old faint rim).
- `tools/check.sh -p hst main_menu` passes (489 tests).
- Shots (in `context/b815/run2/`, not committed):
  - arriving from the title at 16:9 (1280×720) and 4:3 (960×720): no tab, Match clearly rimmed;
  - Back from Tournament's page at 16:9: Tournament rimmed.

## Not verified / not 1:1

- Quit and the Update / Update-all rows open no page (Quit closes the game, Update opens the browser,
  Update all runs in place), so they have no Back test.
- The main menu is ours to design (PLAN: the front-end needn't match the original). No comparison with the
  original was made.
- The list-style main menu (`HST_MAIN_STYLE=list`, a hidden fallback; the default is the Clubhouse) was not changed. The fix only runs on the Clubhouse.
