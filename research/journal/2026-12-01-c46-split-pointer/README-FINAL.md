# C46: split main_menu/pointer.rs

`pointer.rs` (876 lines) is now 197 lines (hit rects, `Act`, `hit_at`, `over`, `mouse_idle`, `device`, `touch_act`) plus
`pointer/point.rs` (`Menu::point`, `choose`: what an act does), `pointer/system.rs` (the `pointer` system, `State`) and
`pointer/tests.rs` (its tests). Code moved as is; only paths and visibility changed. `tools/check.sh -p hst main_menu`:
412 passed.

Open tasks narrowed: F33, B799, F31 now name `pointer/point.rs` instead of `pointer.rs` (their changes are to acts on
cards). F31 is still over the size limit and needs a split by its own session.

## Not verified / not 1:1

none
