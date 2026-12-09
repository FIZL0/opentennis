# B978 Desktop Auto Menu Size reads physical pixels

## What was going on

B976a made desktop Auto always 100%, which hid the real bug. Before that, B969's easing (100% up to 1080 px tall, smoothstep down to 80% at 1800 px) was fed the view's logical height. A 4K screen at 1.6x OS scaling is 1350 logical px tall, so it got about 94% instead of the 80% an unscaled 4K gets.

## Fixed

- `crates/hst/src/play/main_menu/auto_size.rs`: the B969 easing is back with the same thresholds, now in physical px. New `measured_h`: desktop uses logical height times the window's scale factor; touch screens keep logical px, so B608's phone sizing is unchanged.
- `main_menu.rs`: `apply_menu_scale_on` passes the measured height through.
- `options.rs`: the settings test expects Auto at 80% for 2160 px again.

## Checked

- New tests in `auto_size_tests.rs` failed on main before the fix: `menu_size_auto_is_continuous` (1.0 at 2160 px, wanted 0.8), `menu_size_auto_reads_physical_px` (4K: 1.0, wanted 0.8), `menu_size_follows_a_resize` (2400x1500: 1.0, wanted between 0.8 and 1).
- After the fix all pass, including 4K at 1.6x scale giving 0.8.
- `tools/check.sh -p hst main_menu`: 760 passed, three runs in a row.
- Test isolation: the layout tests share the process-wide menu scale with the pointer tests. The first run flaked the hover and click tests because the new tests left the scale at 80%. The helper now takes turns through a mutex and restores the scale it found. Stable after.

## Not verified / not 1:1

- No on-screen check on a real 4K monitor at 1.6x. The headless test sets the scale factor override instead.
- Menus are ours to design, so there is no comparison with the original.
- The HiDPI laptop case (B570): a laptop at 2x scaling with a 1600+ physical-px-tall screen now also gets smaller desktop menus, as the task asked.
