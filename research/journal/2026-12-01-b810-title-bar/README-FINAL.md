# B810 — Menu title bar takes the original's shape

## What changed

- The menu top bar now looks like the original's Challenge Mode screen: a thick coloured band with fine
  horizontal stripes across the full width, and a title tab hanging below it, set in from the left edge with
  slanted left and right sides.
- A white rim runs along the lower edge of the band and the tab.
- The F47 tile zoom uses the same shape: the tile morphs into the slanted tab, and the band wipe uses the
  striped band.
- Works at any aspect ratio.
- Tab proportions are scaled down from the original (see Not verified).

## Files

- `crates/hst/src/play/main_menu/title_bar.rs` (new): `Draw::title_bar(words, band)` draws the band, the tab,
  the stripes, the title words and the Back hit. `Trap` is the slanted box (a straight middle quad, a turned
  quad along each slant, and a small rounded patch at each foot corner). Outline layers are the same shape
  grown, dark then white, then the fill.
- `crates/hst/src/play/main_menu/` draw frame, `look::top`, and the Continue page's tab: all call
  `title_bar`. The old `Draw::title_tab` box is gone. `look::top` returns the tab's slanted right side at the
  pills' height, so the Settings/Mods pill row starts right of the slant. `home.rs` header room uses the new
  tab width.
- `crates/hst/src/play/slide/zoom.rs`: the morph is a `Trap` from the tile (rounded box, no lean) to the tab.
  Corners square up early and the lean comes in late (cubed). Recolour finds the band by the shared
  `BAND_FILL`.

## Checks

- `tools/check.sh -p hst title_bar`: 5 pass (side quads stay inside the shape, cover the slanted corners,
  corner patches stay inside the slant at any lean, plain box has no side quads, tab set in from the left).
- `tools/check.sh -p hst slide`: 13 pass.
- Shots in `context/b810/`:
  - `side.png`: side by side with the reference.
  - 16:9 Game Selection and Settings.
  - 4:3 Settings (pill row still fits).
  - Portrait 600x1000 Settings.
  - 1680x720 Extras.
  - `context/b810/run4/a1`–`a4` and `b1`–`b2` (`HST_SLIDE_SLOW=10`): Play tile zooms in and back. The tile
    leans into the slanted tab and lands cleanly.

## Not verified / not 1:1

- Menus are ours to design (PLAN), so this is judged by eye against one reference picture, not measured.
- Proportions are scaled down. Our tab is set in about 13 units from the left, versus about 40 at the
  original's scale, and its sides lean 1.4 units per unit down, versus about 1.7. This keeps room for the
  Settings/Mods pill row at 4:3. The original's text is larger.
- The stripes' pitch and darkness are by eye.
- Mid-morph, the turned side quads poke a few units above the morphing box's top corners while the box's top
  is on screen.
- The tab words don't take the stripes' shading.
- The Clubhouse home's own "Main Menu" pill (top left of the home screen) is not a title bar; left as is.
- Continue's zoom was not shot (no saved games in the test profile).
- Band thickness was left at 14 units of fill (17.5 with its rims). That is already as thick as the reference's
  band for its tab depth (the reference's is a little thinner relative to its tab), so the stripes, not more
  height, give the band its weight. If it still reads as thin by eye, it can go to 16 without touching the layout
  under it.
