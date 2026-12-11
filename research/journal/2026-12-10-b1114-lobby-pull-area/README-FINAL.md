# B1114: a drag on the online lobby scrolls only over its rows

## Problem

B1113's `pull::lobby` (`crates/hst/src/play/main_menu/pointer/pull.rs`) took any up/down drag on the online Lobby screen while its rows overflowed. That included a drag that started on the top bar or the buttons.

## Reproduced

New test `a_drag_above_the_lobby_rows_leaves_them` in `crates/hst/src/play/main_menu/pointer/list_pull_tests.rs`:

- window 21:9, 1050x450
- hosting sample lobby whose rows overflow
- finger down on the Back pill above the rows area, dragged up 20 px

On the unfixed code it failed: `lobby_top` became 8.82 instead of 0.

## Fix

- New `on_lobby_rows` in `pull.rs` converts the rows area (`Menu::lobby_area`, top and bottom, spanning the window's width) to screen space. It uses the same `hit_at` placement that `pull::takes` uses for other lists.
- `pull::lobby` takes a pull only when its `Pull.p` is inside that area.
- A drag elsewhere falls through to the old cursor stepping.

## Decision

The area counts across the full window width. So a drag beside the cards, for example on the scroll bar, still scrolls.

## Verified

- `tools/check.sh -p hst list_pull_tests`: 9 passed
- `tools/check.sh -p hst lobby`: 80 passed

## Not verified / not 1:1

- Front-end and menu behaviour is ours to design (PLAN.md), so there is nothing to compare with the original.
- Not tried on a real touch device. Only the pointer-system test covers it.
