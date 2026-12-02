# B842 — Start on the main menu opens Settings (keyboard N too)

## Task

On the main menu with nothing over it, Start opens Settings whatever row is highlighted, for a pad's Start and the
keyboard's N. The splash's first press and the select's name picker stay unchanged.

## Before

B817 had made a pad's Start (which also counts as ✕) and the keyboard's Enter open Settings on the main menu
(`start_settings.rs`, checked before the tile handling in `menu_main_step.rs`). The pad path already worked from every
row. B817's review fixes had removed N on the main menu (Enter only), so N did nothing there.

## Change

- `crates/hst/src/play/main_menu/start_settings.rs`: adds `START_KEYS` (N, Enter, numpad Enter).
- `crates/hst/src/play/main_menu/step_sys.rs`: uses `START_KEYS` as the keyboard's Start on the main menu, only while
  `start_opens_settings()` holds (the main screen with no Continue screen or popup over it). Elsewhere N stays the
  name picker key.

## Test

`start_settings_every_row` steps a pad Start (Start + ✕ together) and the keyboard Start from every main-menu row and
checks that Settings (the Display page) opens. It also checks that `START_KEYS` holds N and Enter.
`tools/check.sh -p hst start_settings` passes.

The task's files line named `main_menu.rs`, `menu_impl.rs` and `home.rs`; none needed changing.

## Not verified / not 1:1

- Not tried in a live game (no "show me"; unit tests of the press handling only).
- The Continue row only appears when there is a save. The test runs without one, so that row was not stepped in the
  test. It uses the same code path.
- The main menu doesn't have to match the original (PLAN.md), so there is nothing to check against PCSX2.
