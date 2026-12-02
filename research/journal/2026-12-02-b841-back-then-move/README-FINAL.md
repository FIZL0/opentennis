# B841: Backing out of a menu page and moving the cursor at once

Backing out of a menu screen and pressing a direction before the slide finished left the page animation broken. The page's title tab flew into the neighbouring tile, and the chosen tile snapped into place on landing. It now lands on the tile it came from, as the home draws it.

## Cause

- Backing out of a page that a home tile opened (or Continue's page) plays the F47 zoom back into that tile (`crates/hst/src/play/main_menu/slide.rs`, `Slide::flow`, `slide/zoom.rs`).
- B809 made that zoom follow the home's chosen tile every frame, so it lands on the tile as it breathes.
- Once the cursor moved to another tile mid-zoom, the zoom followed the new tile's box. The page's title tab flew into the neighbouring tile, still wearing the old tile's name and colour. The newly chosen tile was cut out of the home screen until the zoom landed, and on landing it snapped into the other tile.
- The zoom's start also took the chosen tile's box, whichever tile it was.

## Fix

- New `Zoom::follow` in `zoom.rs`. While the chosen tile is the one the zoom came from, it follows that tile as before.
- Once the cursor has left it, the zoom lands on that tile as the home now draws it, not chosen. That is its plain box, found in the home's quads (its outer dark band), with a white ring instead of gold (`Zoom::lit`, passed to the morph's ring colour).
- The newly chosen tile shows normally, with the home, from its first visible frame.
- The zoom back in starts from the stored tile and lets `follow` place it.
- Plain slides (pages opened from a pill, e.g. Settings, Mods) were not affected. There the cursor move only changes the home's own draw.

## Tests

- New `crates/hst/src/play/main_menu/slide/tests_cursor.rs`. It runs the real menu draw and steps through the slide frame by frame.
  1. `back_then_move_mid_zoom`: from the Match tile and from Continue's page, ✕, settle, Back, then one frame later move the cursor. On every frame the zoom still targets the tile it left, inside that tile's box, not the chosen one. The new tile's gold border shows with the home, the zoom ends, and the last frame is the home as drawn. Fails without the fix ("lands in its own box").
  2. `back_then_move_mid_slide`: the same for the Settings and Mods pills (plain slide). It settles on the home as drawn.
  3. `back_and_move_repeated_fast`: 24 rapid in/out/cursor presses, one to four frames apart, never letting a slide finish. It then settles on the page shown and on the home, as drawn.
- `cargo test -p hst --bin hst slide::`: 23 passed.

## Not verified / not 1:1

- No live run. Shot runs read no keys or pads (P62), so the fast back-then-move was checked only in the headless tests. It was not seen on screen in the renderer, nor by eye with `HST_SLIDE_SLOW`.
- The landing tile's box comes from the home's drawn quads (the plain tile's outer band). If that lookup ever fails (e.g. the window is resized during the zoom), the zoom lands where the tile last breathed, up to about 2.5% off: a small snap at the end.
- Original: none. Menus need not match the original (user 2026-10-12).
