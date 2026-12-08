# T151 — mouse tests pin the pointer's view

The three tests in `crates/hst/src/play/main_menu/pointer/tests.rs` that take `MOUSE_TESTS` and run the `pointer`
system (`resting_mouse_keeps_the_pads_cursor`, `the_mouse_drags_a_player_card`,
`a_click_after_the_window_lost_focus_acts`) now insert `PinnedView(1.0)`, as T150 did for the profile tests. With it
`pointer` measures in the whole window at Menu Size 1, not the process-wide view and Menu Size other tests running
in parallel change. Their click points already assumed exactly that, so no point moved.

Checked: `tools/check.sh -p hst main_menu` passed 766 tests, three runs in a row.

## Not verified / not 1:1

none (test-only change, no gameplay or rendering).
