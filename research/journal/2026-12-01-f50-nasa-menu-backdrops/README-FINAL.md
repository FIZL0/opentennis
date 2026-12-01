# F50: NASA photo backdrops for the menus

State: FINAL.

Concept: K11 round 2 (https://claude.ai/artifact/B2jaMrpy4MRfqKZwMVsJ9k). Concept journal:
research/journal/2026-12-01-k11-nasa-menu-backdrops/.

## What was built

The person approved one option per screen on the K11 page:

- Challenge: "Cloudscape Over the Philippine Sea" at Soft.
- Gauntlet: "Sunset from the ISS" at Soft.
- Tournament bracket: "ISS044-E-45215 Milky Way" (Milky Way over Earth's edge) at Mid. The person asked for
  the medium blur here instead of the Soft the page showed.

Strengths (blur at 2048 px wide, then at the 1280x720 bake):

- Soft: Gaussian blur 5 px (3.1 px at 1280), 20% of the screen's colour, 15% darker.
- Mid: blur 12 px (7.5 px at 1280), 40% of the screen's colour, 30% darker.
- All three are 15% desaturated.

Tints:

- Challenge: navy (20, 40, 90).
- Gauntlet: red-gold (150, 80, 45).
- Bracket: plum (70, 40, 90).

The night photo is brightened 1.25x before the blur, because the blur washes out the stars. It is cropped
from 24% of its height down, so the space station's hardware at the top is left out, as on the concept page.

## Files

- `tools/backdrops.py`: downloads the three photos from Wikimedia Commons into `context/backdrops` by default,
  then bakes them. Output: `crates/hst/assets/backdrops/orbit.jpg` (55 KB), `dusk.jpg` (30 KB) and
  `night.jpg` (29 KB), all 1280x720.
- `crates/hst/Cargo.toml`: the `image` crate's `jpeg` feature is turned on so the pictures decode.
- `crates/hst/src/play/main_menu/backdrop.rs`: loads the three pictures at startup with `include_bytes` and
  decodes them with `image`. `Tex::Backdrop` draws one picture cover-cropped about its middle to any window shape.
  It is never stretched.
- `crates/hst/src/play/main_menu/arena.rs`: lays the photo over the drawn orbit and dusk stage (sky, stars,
  planet). If a picture cannot be read, the drawn stage still shows.
- `crates/hst/src/play/main_menu/tour_screen.rs`: lays the Milky Way over the bracket page's drawn sky and stars.
  It sits under the floodlight beams, the trophy glow and the panels.
- `CREDITS.md`: NASA is credited for each photo with its Commons link. The photos are public domain. The credit
  reads "Courtesy of NASA; NASA does not endorse this project". No NASA logo is used.
- `GLOSSARY.md`: added "Backdrop".

## Tests

- `backdrop::tests::backdrops_read`: each baked picture decodes at 1280x720.
- `backdrop::tests::backdrop_covers_without_stretching`: the crop keeps the view's shape, stays inside the
  picture, and uses one whole side. Checked at 4:3, 16:9, 21:9 and a tall phone shape.

## Checked by eye

`tools/shot.sh` with `HST_MENU=challenge-list`, `gauntlet-ladder` and `tour-standings`. The shots are in
`context/f50/`. Side by side with the K11 Soft mocks for Challenge and Gauntlet, they look the same.

## Not verified / not 1:1

- Menus are ours to design (PLAN.md), so no comparison to the original beyond the concept's by-eye look; the original's Challenge photo amount of blur was judged from one PCSX2 screenshot in K11.
- The bracket at Mid was not shown on the concept page in combination with the ISS044 photo (the page showed ISS044 on the bracket at Soft, and Mid only with the ISS-41 photo); the Mid numbers were applied as defined there.
- Screen tint colours for Challenge (navy) and Gauntlet (red-gold) were not written down in K11; picked from each screen's sky colours, and the shots match the page's mocks by eye.
- Shots were taken at 16:9 only; other shapes are covered by the cover-crop unit test, not by screenshots.
