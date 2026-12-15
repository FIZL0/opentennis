# B1083: Clubhouse tile icons scale with their tile

On the Clubhouse home, the white tile icons (F131) on Tournament and Find a lobby did not scale with their tile like the other tiles' icons. They now do.

## Cause

`clubhouse/tiles.rs` `parts` sized each icon so it stayed clear of the tile's name. If the name was short, the icon sat beside it, up to 44 px on a 60 px tile. If the name was long, the icon was smaller and sat under the name at the foot. "Tournament" and "Find a lobby" are long names, so they got 24 px icons, while Match and Mods got 44 px and Challenge got 42.4 px. On narrow three-across tiles, some tiles showed an icon and others showed none.

## What changed

- **`crates/hst/src/play/main_menu/clubhouse/tiles.rs`.** The icon side depends only on the tile's box: 44/60 of the tile's height (`ICON_SHARE`, 44 px on a full-size 60 px tile, so it keeps that share at every Menu Size), capped by the width left after 96 px of tagline room. The icon is centred at the tile's right. The new constant `TAG_ROOM` is 96 px. A long name runs over the faint (~40 % white) icon's left edge. The name is drawn on top and stays readable.
- **`crates/hst/src/play/main_menu/clubhouse/tests_icon_size.rs`** (new). `every_tile_icon_scales_with_its_tile` covers windows 1950x900 (19.5:9), 1920x1080 and 1280x720 (16:9), 1024x768 (4:3), 844x390 phone with safe area, and 390x844 portrait. Menu Size is 0.5, 1.0 and 1.5 (min, auto, max), with the touch pad on and off. Tiles of the same size must wear icons of the same size, or all none. On every two-across tile (160 px wide or more), the icon is exactly `ICON_SHARE` of the tile's height. The spec review pointed out the old fixed 44 px cap; the share replaced it.
- **`crates/hst/src/play/main_menu/clubhouse/tests.rs`.** `taglines_fit_beside_their_icons` no longer requires the icon to be clear of the name. It only requires the icon to be inside the tile. The tagline keeps 96 px of room, which fits Find a lobby's longest one-line count ("Looking for lobbies...", 94 px). On very narrow tiles (about 127 px wide, three across), no tile shows an icon, consistently.

The new test fails on main's `tiles.rs` with "Tournament's icon Some(24.0) beside Local's Some(44.0) at 1950x900, Menu Size 0.5, touch false". It passes with the fix.

## Checked

- `tools/check.sh -p hst clubhouse`: 64 passed, including the tagline and lobby-count fit tests.
- Shots in `context/b1083/run1/` (not committed):
  - Before: `HST_MENU=main` at 1280x720, where Tournament and Find a lobby icons are visibly small (`before-16x9.png`). Side-by-side crop in `before-after-crop.png`. Test output in `before-test.txt`.
  - After: `HST_MENU=main` at 1560x720, 1280x720 and 960x720, each at Menu Size Auto, 50 % and 150 %. All tile icons are the same size (`after-*.png`). Test output in `after-test.txt`.

## Not verified / not 1:1

- The front-end is ours, with no original to match. This is checked by eye and by the test, not against the original game.
- Long names overlapping the faint icon is a design choice. The brief asked for equal icon sizes, and a 170 px tile can't give that while keeping "Tournament" clear of the icon. It was judged readable from the shots only, not on a phone.
- Phone layouts were checked as desktop windows and test layouts, not on a device.
