# B813a — follow-up checks on the tile-to-tab zoom (wide windows, Continue's title, colour)

## What changed

- `crates/hst/src/play/main_menu/slide/zoom.rs` (`bled`): on wide windows the band's wipe jumped on landing. Its part past the 4:3 screen was drawn as a centred quad, and a Span quad can't end short of the window's right edge. Render bleeds Span walls up to the window's top when they are within half a percent of the view's top, so once the wipe landed and the band was drawn as Span again, its top two stripes suddenly reached the top across the right of the window. The fix: the wipe's centred part now carries on past the view's top and right edges the way render bleeds a Span wall (same half-percent rule, the view's height share worked out from the view's top left). The tab itself did not jump: its Span quads never touch the view's edges on a desktop window, so the morph needed no bleed strips.
- No code change for Continue's title or the colour check; both are covered by tests only.

## Check 1: wide windows (HST_SIZE '2560 800', HST_SLIDE_SLOW=10)

- Before the fix, rows 0–2 darkened across the right of the window on the landing frame (about 1.5 px at a 4096×1280 capture), and lightened again on Back's first frame.
- Test `lands_without_a_jump_on_a_wide_window`: places each frame's quads the way render.rs does (place, vplace_in, bleed_out) on 2560×800 and 1600×600 at Menu Size 1 and 1.6. It compares the tab, the tab stripes, the band and the band stripes (right tenth of the window) between the last morph frame and the landed one, opening and Back. Each must be within half a pixel. It fails without the fix (band stripes' top 0.22 % vs 0 %).
- Live captures: `context/b813a/run1` (before) and `context/b813a/run2` (after), 4096×1280 shots every 0.04 s. In run2 the band's top rows at x=2000 and x=3900 do not change on landing or on Back's first frame. The tab's last step is a one-pixel creep, like the steps before it.

## Check 2: Continue's page title

- Continue's saved games page opens only from the Continue tile, so the fallback label is the tile's name, "Continue", which is also its own title.
- Back from a match, the page keeps the tile's name and colour. Shown first thing, it reads its own words.
- Test `continues_page_reads_its_own_name`. No code change.

## Check 3: colour on landing

- Test `no_colour_jump_when_the_page_hue_differs`: a page whose own band colour differs from the tile's goes through Slide::flow open and back at a tenth of a frame per step. Every opaque fill along the top (tab fill, band) is the tile's colour on every frame, landed or not.
- No code change.

## Not verified / not 1:1

- Menus are ours to design (PLAN.md), so there is no comparison with the original game.
- Safe-area insets (a phone's notch) and fixed Aspect Ratio bars were not captured live. The bleed rule copies render's, and the unit test runs without insets. Past the window, my version reaches further than render's (off screen, not visible).
- Only Play's page was captured live. Continue was checked by test only.
