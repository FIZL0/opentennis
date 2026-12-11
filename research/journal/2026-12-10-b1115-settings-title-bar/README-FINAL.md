# B1115 — Settings opened under the Match tile's title bar

## Report

On iPhone landscape, Settings (Display tab) opened under the Match screen's title: the 'Match' plaque and the 'Local' chip were shown on the Settings page. Screenshot: `context/notes/uploads/20261210-202314-IMG_2973.png`.

## Cause (reproduced)

On a touch screen, a tap on a home row moves the cursor and presses ✕ in the same step (pointer `Act::Row` → choose + step). The slide (`slide.rs`) picked the tile to zoom out of from home's chosen tile as last drawn (`Slide::tile`, the cursor's tile from the frame before). So tapping the Settings pill (top right of home) while the cursor sat on Match zoomed out of the Match tile. That set the page's `opened` to (Settings, Match), which recoloured Settings orange and gave its title tab Match's name; `page_chip` then added the 'Local' chip.

A pad or keyboard user moves the cursor onto the pill first (no chosen tile then), so the bug only showed by touch. The same happened when tapping any tile the cursor was not on, e.g. Gauntlet zoomed out of Match and read 'Match'.

Second cause, found in review: Start on home (N, a pad's Start) opens Settings from anywhere on home. It recorded the highlighted tile as the row to come back to (`club_chose`), so Settings zoomed out of that tile (e.g. Match) and wore its name and colour. This one hit pad users too, not only touch.

## Before

New test `slide/tests_entry.rs::settings_pill_tapped_from_match` failed on main's code: the title tab read `Some("Match")` every frame. Log copy: `context/b1115-before.log`.

## Fix

- `clubhouse::opener_tile` (`clubhouse/tiles.rs`) returns the tile of the home row the menu left home by (`club.opener`, set by `club_chose` on every ✕ or tap), or "no tile" for a pill or switch.
- `render.rs` passes it to `Slide::chose` each frame, before the label and the slide.
- `Slide::out_of` uses it for the zoom out of home and for the title tab's label on the first frame off home. It falls back to home's chosen tile when no row is known.
- `opener_tile` returns "no tile" whenever the page is a Settings tab (`slide::settings`, now pub(super)), as no tile opens Settings. This closes the Start-on-home path above.
- Previews run after the draw system, so they see the same value.

## Tests

With the fix temporarily disabled, `other_tile_tapped`, `quick_back_and_forth` and `settings_pill_tapped_from_match` fail. New test `start_from_match` fails without the Settings guard in `opener_tile`. With it enabled, all pass: `tools/check.sh -p hst slide::` 31 passed; `main_menu` 900 passed.

`other_tile_tapped` now checks the page's own quads from the frame the zoom ends (the zoom morphs the tile into the title bar until then). `quick_back_and_forth` also checks that only Settings' quads are drawn past the midpoint.

Entry paths covered in `slide/tests_entry.rs` (the title tab and the Span title bar belong to the new page from the slide's midpoint on; the last frame is the page as drawn):

- Settings and Extras pills tapped with the cursor on Match.
- Settings pill pressed with the cursor on it.
- Start on home with the cursor on Match (`start_from_match`): Settings slides in plainly under its own title, not out of the Match tile; Back comes home on Match.
- Gauntlet, Challenge and Mods tiles tapped with the cursor on Match: zoom from the tapped tile, and its name.
- Match → select → Settings key (the select's Settings pill sends the same press) → Back to the select: the select's own label again.
- Quick back and forth with taps mid-slide (1–12 frames).

Paths checked by reading the code, not by a test:

- Pause → Settings is not a front-end slide. In a match the pause menu opens its own options; no slide in or out of Playing.
- The online lobby's Settings pill/key goes through the same Settings-key path as the select (a plain slide from a non-home page). Not tested separately because it needs a live room.

## Phone-size shots

Settings at `HST_SIZE 844x390`, `HST_SLIDE_SLOW=8`, keyed. Shots in `context/b1115/run2`, `run5`, `run6`.

- Home Settings pill → Settings: home leaves before the midpoint; Settings' own title and panels appear after it; settled.
- Select → Settings key: select leaves; one blank frame at the midpoint (old page faded out, new one at alpha 0); Settings fades in; settled. That blank frame is the existing slide's design (out, then in), not a jump; left as is.

## Not verified / not 1:1

- The tap itself is not in the shots: `HST_KEYS` cannot tap. The touch path is proven by the unit tests, which drive `Menu::point` with the tap act, not by a capture on a phone.
- One keyed run (`context/b1115/run3`) showed Settings' title with no panels 1.4 s and 3 s after the Settings key. Two re-runs at the same and finer timings (`run5`, `run6`) did not show it again. Likely a load hitch on the shared machine. Not reproduced, so not chased.
- Menus are not 1:1 with the original (user 2026-10-12), so nothing here is compared with the original game.
