# B969: Menu Size Auto follows the window live

User ask (2026-12-07): with Menu Size on Auto, the menu should follow the window when it is resized, smoothly, with no jump.

## Before

On desktop, Auto was a single step in `Settings::menu_scale_on` (`crates/hst/src/play/main_menu.rs`): 100% up to 1440 logical px of view height, 80% above it. Resizing across 1440 px jumped the menu size by 0.2.

The new test `menu_size_auto_is_continuous` (`crates/hst/src/play/main_menu/auto_size_tests.rs`) reproduced this on the old code: it failed with "jump of 0.19999999 at 1441 px".

## After

- New module `crates/hst/src/play/main_menu/auto_size.rs`. `desktop(h)` gives 100% up to 1080 px, 80% from 1800 px, and a smoothstep between them (0.9 at 1440 px, the old step's midpoint).
- Phones' touch rule and `fit_scale`'s cap are unchanged.
- `fit_grid` already re-applied the size every frame, so the main menu did re-lay out on resize before this change. The "does not resize" the user saw was most likely the step itself (at 1440 px, or a flat 100% under it).
- Test `menu_size_follows_a_resize` runs `fit_grid` on a window resized from 2400×1500 to 1280×720 and checks that `MENU_SCALE` follows (between 80% and 100%, then 100%). A separate resize system was tried, but the spec review found it redundant with `fit_grid`, so it was removed.
- `options.rs` test `menu_size_scales_centred` sampled 1440 px expecting 100% (the old step). It now samples 1080 px.

Check: `tools/check.sh -p hst menu_size`, 6 tests passed.

## Not verified / not 1:1

- Not checked live by resizing a real window. The run was unattended, with nobody to watch the window.
- The menu size is ours to design, not taken from the original game, so no 1:1 check applies.
- The curve's endpoints (1080 px and 1800 px) are my choice; the brief left them open.
