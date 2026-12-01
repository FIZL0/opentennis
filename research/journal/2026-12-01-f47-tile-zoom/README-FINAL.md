# F47 Zoom-in menu transitions from home tiles

**Result: built option C from concept K12.** The clubhouse home tile you press grows into the title tab of the page it
opens. Back plays the same move in reverse, back into the tile.

## What it does (times in ms from the press)
- 0–100: press squash on the tile.
- 100–540: tile → tab morph on a spring (open 420 ms, bounce 0.2; close 400 ms, bounce 0.12).
- 220–540: bar wipe across the title band.
- 100–540: the tile's name flies to the tab and cross-fades into the page's own title words over the last 30 % of the morph.
- 100–320: the home screen slides out.
- From 260: panels stagger in, sorted by top edge, 420 ms each.
- While that page stays open, the title band and tab take the tile's colour (`clubhouse::hue`).
- Continue (the saved-games page on the Main screen) zooms too. The slide is now keyed on a page (screen plus the saved
  flag), not on the screen alone.

## Code
- `crates/hst/src/play/main_menu/slide/zoom.rs` (new): Zoom, Tile, split of a page into back / band / tab / rest,
  recolour, spring.
- `crates/hst/src/play/main_menu/slide.rs`: Page, `flow()`, `leaving()`, and the `HST_SLIDE_SLOW` debug env var
  (slow motion).
- `crates/hst/src/play/main_menu/clubhouse.rs`: `chosen_tile`.
- `crates/hst/src/play/main_menu/render.rs`: calls `flow`.
- `crates/hst/src/play/main_menu/previews.rs`: the home's 3D player card rides the home screen out. It stays at full
  opacity until the home has half faded, and keeps its place in the draw order.
- Tests: `tools/check.sh -p hst slide` gives 13 passing, 5 of them new in `zoom.rs`.

## Checks
- Slowed-down shots with `HST_SLIDE_SLOW=10`, kept in `context/f47/` (not in the journal):
  - run2 at 16:9: Play tile, and back.
  - run3 at 1680×720: Settings and Challenge tiles, and back.

## Not verified / not 1:1
- The bottom description ticker is not part of the zoom. It is drawn separately and shows at once.
- Pressing again mid-zoom restarts the slide. It does not reverse from where the spring is.
- Settings pages take the tile's gray in the top band.
- No reduced-motion setting, and no pop-up scale-in. Those come from options A and the recommendation, not from C.
- 3D cards pop instead of fading. The home's card disappears once the home is half gone, and comes back in one go at
  the end of Back. The opened page's card (e.g. Challenge) disappears at the start of Back.
- Not tried on phones or touch, or at a tall (portrait) window. 4:3 was not shot separately; 16:9 and 1680×720 were.
- Continue's zoom was not captured in a shot: the save list was empty in the test profile.

## Spec review findings left open

- Interrupting: pressing Back mid-zoom snaps the page to landed, then plays the close (the slide keeps the page's quads, not the frame on screen).
- Draw order: the morph and flying name draw over everything; on the landing frame the tab drops back to its own place (no overlapping panel seen in shots). On close the band draws over the returning home.
- The morph starts from the tile without its breathing scale (up to about 2.5 % size jump on frame 0).
- `recolour` needs a band quad at exactly [0,0,640,14]; a page drawn otherwise keeps its own colour.
- The band wipe and morph target assume the menu view is centred in the window; safe-area insets and portrait windows weren't shot.
- Classic (non-Clubhouse) menu: Continue now plays the plain slide in and out (before: no transition).
- Fixed after review: going back into a different tile than the one opened (e.g. after deleting the last save) keeps the opened tile's colour in the morph.
