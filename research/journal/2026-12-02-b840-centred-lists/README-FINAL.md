# B840 — scrolling menu lists keep the cursor centred

## What changed
- `home::scrolled` (shared by the home list, the tournament setup "Who's playing?" list and the online hosts page) now scrolls a whole row at a time, so the highlighted row's middle sits at the middle of the room. It holds at the first row's top and the last row's foot, with no blank past either end beyond the less-than-a-row left by whole-row snapping, as before. The math is the pure function `home::list_shift`, unit-tested by `scrolled_keeps_the_cursor_centred`.
- Hover moves the cursor in these menus, so a stateless centring would scroll the list under a resting mouse (a runaway). When the mouse is active (not `MOUSE_IDLE`) and over the list's band, the list keeps the shift it last drew at and only moves enough to show the hovered row. The last shift is remembered per list in a small static, keyed by the list's place on the view and its row count.
- Settings pages (`options.rs`): `page_top` now centres the chosen row, at the nearest whole-row position. Graphics' pinned first row scrolls with its label and divider, so it can be up to one row off the exact middle. The draw uses the new `page_view` (a minimal move from the remembered `rows_top`). The step in `menu_impl.rs` centres only when the cursor actually moved: a tap or a stepped value leaves the rows where they are. A first version re-centred on a tap and broke the pointer test `hover_then_click_and_arrows`.
- Test: `scrolled_pages_keep_the_cursor_centred` (all aspects at Menu Size 1, 1.5 and 2). `short_pages_scroll` is updated: ↑ now moves back up instead of keeping the view. This is a user decision from 2026-10-21, replaced by this task.
- Shot check: `HST_SIZE='1280 480' HST_MENU=tour-setup` with ArrowDown presses via `HST_KEYS`. With the cursor on row 7 of the setup list, five rows show above and five below. Pressed on to "Final On", the list holds at the foot with Draw as the last row. Shots are in `context/b840/` (not committed).

## Not verified / not 1:1
- Menus are ours to design (PLAN.md), so there is no comparison against the original game.
- The Controls table (`options.rs` `controls_top`) keeps its old just-enough scroll. Its hover goes through `controls_choose`, which recomputes the top, so centring there would scroll under the mouse. The task named the Settings pages' scroll.
- The online hosts page and the home list were checked through the shared function's unit test only, with no shot. They rarely have more rows than fit.
- Mouse and touch behaviour (the list held while pointing) was checked by reasoning and the pointer tests, not live with a real mouse.
