# B1148 — the Daily challenge page at the select's size

## Report
On an iPhone on its side, the Daily challenge's page (the Online screen) was drawn at Auto Menu Size 140%, while the character select it opens fits at 130% (B616's cards-fit shrink). The top bar shrank during the slide. B1147 fixed the same for Match, Gauntlet, Challenge and Tournament.

## Cause (reproduced)
- `roster/fit.rs` did not list Online among the screens that share the select's size, so it took the size its own layout allowed.
- Before: new test `online_page_takes_the_selects_size_on_iphones` (`crates/hst/src/play/main_menu/tests/look_settings.rs`) fails on main's code: iPhone 15 Pro (view 734x372 pt) gives Online 1.4, select 1.3.

## Fix
- `crates/hst/src/play/main_menu/roster/fit.rs`: `shares_select` now includes `Screen::Online`, so `fit_scale` gives it the select's size (`select_scale`).
- The online lobby's size (`online/lobby_scale.rs`, which applies only to the Lobby and online Chars screens) is unchanged, so that file needed no change. The test also asserts that `fit_scale(Lobby)` stays at Auto.
- The older test `menu_size_fits_the_view` expected Online to take any size; it now expects the select's size there.

## Check
- New test passes. `tools/check.sh -p hst`: 1026 tests passed.

## Not verified / not 1:1
- Not run on a real iPhone or in the iOS build. Checked through the sizing function with the iPhone window sizes and safe areas, as B1147's tests do.
- The Online screen's other use (the hosts list) also takes the select's size now: smaller only where the chosen Menu Size is more than the select fits (a phone's Auto, or a big size on a desktop); unchanged at 100%.
- The front-end is ours to design (PLAN.md), so nothing is compared with the original.
