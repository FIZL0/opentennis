# B809 Tile zoom polish (follow-up to F47)

## What changed

- Back mid-zoom (or pressing the tile again while it zooms back in) now turns the zoom round from the frame on screen and plays it backwards to where it started. Before, it started the opposite zoom from the end state.
- `Zoom` in `crates/hst/src/play/main_menu/slide/zoom.rs` has its own clock (`start`, `turned`, `turn()`, `clock()`). `Slide::turn` in `slide.rs` spots a change back to the page the zoom left (`left`) and turns it. It can turn any number of times.
- A turned zoom that ends early no longer leaves a plain slide's tail after it.
- The home's 3D player card stays hidden while the returning home is under half visible, then rides it.
- The morph now starts from the tile's box as drawn that frame, breathing scale included. `chosen_tile` in `clubhouse/tiles.rs` scales the grown box by `breath(m.add.clock())` about its centre.
- Safe-area insets and portrait windows: menu UI outside the view is only drawn for flat `Span` "wall" quads, which bleed out to the window's edges.
  - Before, the band wipe and the morph were centred-screen quads. In a phone's notch or status-bar strip, the band and tab only appeared once the zoom landed, and vanished as Back started.
  - Now the wiping band stays a `Span` flat quad. Past 640 units it gets a centred-screen remainder, because a `Span` quad's right edge would snap to the window's edge.
  - The morph adds the title tab's flat strips under its left end whenever it hangs past the view's top-left corner, so it meets the drawn tab exactly.
- The zoom takes the view's top left from the current frame's menu grid (`Slide::set_view`, called in `render.rs`), not the home screen's. It lines up when a page lays out at a different Menu Size.
- Tests: `tools/check.sh -p hst slide` passes. New tests: `back_mid_zoom_turns_round_where_it_is`, `morph_bleeds_like_the_tab_at_the_corner`, `band_and_tab_line_up_on_any_window` (portrait, 4:3, wide; Menu Size 1 and 1.6).

- A zoom that ends on the home screen (Back into a tile, or an opening turned round) lands on the tile as it breathes that frame, not as it was when the zoom began. A zoom back in that is turned round to go out again keeps the home's 3D card riding the home while it is at least half visible.

## Checks

- Slowed shots (`HST_SLIDE_SLOW=10`, fake insets with `HST_SAFE`) are kept in `context/b809/` (not in git).
  - run3: 540×960 portrait window, top 40 px and bottom 30 px insets.
  - run4: 1280×600 window, 60 px side insets and a 25 px bottom one.
  - In both: Play tile open, Back mid-zoom, open again, Back after landing.
- The turn-round continues from where it was. The band and morph reach into the inset strips. The landed tab matches the morph's last frame with no jump.

## Not verified / not 1:1

- This is our menu, not the original's. Menus need not match it, so there is nothing to compare with the original game.
- In a wide window with a top inset (the Safe Area setting's margin), the part of the wiping band past 640 units does not reach up into the top strip until the wipe ends. A `Span` quad can't end there. Short and small, left as is.
- When closing, the page's title words stay at the tab's place while the morph leaves, and hand over late (as F47 made it). Not changed here.
- The morph's corner does not grow with the breath (14 vs about 14.35 units). Not visible.
- Not tried on a real phone or with touch. The insets were faked.
