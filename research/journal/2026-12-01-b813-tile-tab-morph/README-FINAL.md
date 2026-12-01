# B813 — tile zoom into a mode page as one continuous morph

## What changed

- `crates/hst/src/play/main_menu/slide/zoom.rs`: the old morph (a flown tile box, then a cross-swap to the page's tab, then bleed strips) is replaced by one `Morph`. Its rect lerps from the tile's rect to the tab's rect on a spring. The spring is normalised so it lands on exactly 1, so there is no snap on the last frame. Its shape is a slanted trapezoid: the slant grows as s³ while the tile's corner radius shrinks to 0. It draws the page's own tab layers in order: dark outline, white ring (gold → white), fill in the tile's hue, stripes (fading in), and the words. The words are the page's own font quads, mapped from the tab's word origin and scale to where the tile's name sits, at its size. The shadow and the "<" arrow fade in. The tile's other quads (tagline etc.) follow the box and fade out over the first 35%. Back plays the same in reverse.
- `slide.rs` (`Slide::label`, `Page::of`), `title_bar.rs` (`labelled`, thread-local), `render.rs`: while a page opened from a tile is shown, its tab reads the tile's label (Play → Mode page tab "< Play", not "Game Selection"). The tab keeps the tile's colour.
- `render.rs`: turned (slanted) solid quads are no longer snapped to whole pixels. They are grown by 1 physical px with a transparent 1/scale-factor border, so Bevy's UI shader anti-aliases the slanted edges. This fixes the stepped bends of the tab rim and outline in the person's screenshot (`context/notes/uploads/20261201-153142-image.png`). The corner patches give slightly rounded joins.
- `tiles.rs`: `chosen_tile` passes the tile's label.

## Checks

- `tools/check.sh -p hst slide`: 19 pass. New tests: `the_tab_lands_without_a_jump` (open and back stepped by 0.1 frame: biggest rect/word step < 8 units, landing step < 0.05), `the_morph_ends_as_the_drawn_tab`, `spring_lands_exactly`, `a_tiles_page_reads_its_name`.
- Captures in `context/b813/`:
  - `slow10/` and `land/` (HST_SLIDE_SLOW=10, Settings tile, 2048×1152). Frame-to-frame diffs of the tab area shrink steadily to 0 through landing. The last nonzero step is a one-pixel creep like the ones before it, not a jump. `corners_after.png` is a zoomed crop of the settled tab corners: smooth, anti-aliased, rounded joins.
  - `wide/` (HST_SIZE 1600×600): Play → Mode → Back. The tab reads "< Play" and folds back into the tile.

## Not verified / not 1:1

- The menu is ours to design (PLAN.md), so there is no comparison with the original game.
- Only 16:9 and 8:3 were captured. No portrait size was captured; the unit tests are aspect-independent.
- Back was only checked at normal speed in the wide capture, not frame by frame at HST_SLIDE_SLOW=10. The unit test covers its steps.
- Frame-level whole-pixel snapping of the flat (unturned) quads still gives 1-px creeps as the spring settles. This is by design (`render.rs` snaps flat edges).
