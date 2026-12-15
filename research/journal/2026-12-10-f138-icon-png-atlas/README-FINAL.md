# F138: menu icons from the finished PNG set, costume icon dropped

The menu icons were hand-drawn with tiny_skia in `ui_icons.rs`. They now come from the finished pure-white PNG icon set. The costume (shirt) icon is gone everywhere, because the user does not like it (2026-12-10).

## What changed

- **`crates/hst/assets/ui_icons.png`** (new, 768x512, 6x4 grid of 128 px cells). Built from the individual 128 px PNGs in `context/ui-icon-concepts/menu/`, in `UiIcon` order. It is not a straight copy of `ui_icons_atlas.png`, because that atlas still has the costume cell; without it, Lock and Globe sit one cell further left. Before building, each individual PNG was checked to match its cell in the atlas, and to be pure white wherever it shows.
- **`ui_icons.rs`.** The atlas is embedded with `include_bytes` and decoded with `image::load_from_memory_with_format(..., Png)`. `with_glyph_mips` is kept. All the tiny_skia drawing code is removed (the pen, paints, shape helpers and premultiply conversion). `UiIcon::Costume` is removed. `UiIcon::ALL` is now test-only, since only the tests use it.
- **`roster/pills.rs`.** The Character Select costume pill shows no icon. The icon and its gap no longer count toward the pill's width. The seat parameter, which is now unused, is removed. Its only caller, `roster.rs`, is updated.
- **Test.** `every_icon_draws_white_inside_its_cell` now reads the PNG. It also checks that the atlas has one cell per icon.

## Checked

- `tools/check.sh -p hst ui_icons`: 3 passed.
- `tools/check.sh -p hst roster`: 29 passed.
- `tools/check.sh -p hst clubhouse`: 63 passed.
- `tools/webcheck.sh`: clean.
- `HST_MENU=main` shot at 1280x720, `context/b1083/run1/f138-main.png` (not committed). It shows every tile and top-bar icon from the new set.

## Not verified / not 1:1

- The Character Select costume pill with no icon was not screenshotted. It is covered only by the roster tests and the build.
- Menu art is ours, and the front-end does not have to match the original, so nothing is compared with the original game.
