# B844: The chosen tile on a fresh start, after a gamepad's Start or a phone tap

B843 fixed the main menu's chosen tile vanishing around the title screen (splash) after the main menu had been shown once. Its fresh-start report never reproduced with the keyboard, and shot runs read no pad or touch. B844 checks a true fresh start answered by a gamepad's Start and by a phone tap.

## Cause

No bug found. Nothing in the code was changed.

- Gamepad: a pad's Start on the splash reaches the menu as ✕ and Start at once (`step_sys.rs`). On the splash it only takes 1P (`splash_step`). Start's Settings shortcut (B817) applies only on the main menu. The press is a just-pressed edge, so it does not carry to the main menu after the splash's claimed delay.
- Touch: a tap on the splash is the splash's tap-anywhere (its popup's outside act, a ✕ press for the keyboard/touch seat), routed through `Menu::point`.
- Neither path changes what the tile's draw (`clubhouse/tiles.rs`) or `chosen_tile` reads. There is no device-specific branch there. The splash's `tick` sets the screen to Main and the cursor to 0 the same way for every device.

## Tests

Two tests added to `crates/hst/src/play/main_menu/slide/tests_splash.rs`, both using a shared helper `fresh_start`:

1. `chosen_tile_after_a_pads_start_on_the_splash`: `Menu::step` with a pad (ok + name).
2. `chosen_tile_after_a_tap_on_the_splash`: the splash's own drawn hits at the screen's middle, through `Menu::point`.

Each checks that the press takes 1P and stays on the splash. Then it checks that the chosen tile's gold border shows, moved and faded with the menu, from the main menu's first visible frame through the slide, landing on the menu as drawn.

`tools/check.sh -p hst tests_splash`: 4 passed.

## Not verified / not 1:1

- No live run with a real gamepad or on a phone. Shot runs read no pad or touch (P62). The tests drive the menu's own step/point functions, not Bevy's input systems (`step_sys`, `pointer::system`) or the iOS/web touch layers. If the tile still goes missing on a device, the lead is in those input layers or in real frame pacing, not in the menu state or slide.
- Original: none. Menus need not match the original (user 2026-10-12).
