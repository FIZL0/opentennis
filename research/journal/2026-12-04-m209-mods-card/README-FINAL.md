# M209: the main menu's bottom-right card is Mods

Task: the home menu's bottom-right card was "Join by code". Its open animation was broken: the page snapped in over
the visible menu instead of growing out of the card. It also duplicated "Find a lobby". The Mods pill top right opened
the same Mods page, so the card now opens Mods and Join by code stays where it already was.

## What changed

- `crates/hst/src/play/main_menu/clubhouse.rs` (`rows()`): the foot line is now Find a lobby | Mods, where Join by code
  was. The Mods pill top right is gone from the pills.
- `crates/hst/src/play/main_menu/clubhouse/layout.rs`: `is_pill` no longer includes Mods. `is_online_tile` is renamed
  `is_foot_tile` (Find a lobby | Mods). The Mods pill width case is dropped. `club_opens` / `club_open` no longer list
  Join by code: no home row produces it, and the online pages still open it from their Code row.
- The Mods tile keeps its hue and its tagline "New players, courts and looks" (reload line when mods changed).
- Join by code is still reachable from Find a lobby (its Join by code row and the □ button, from B496).
- Tests moved to the new layout: clubhouse `tests_back`, `tests_order`, `tests_settle`, `tests.rs` layout sets,
  `switch.rs` `find_and_mods_are_tiles_whatever_the_toggle`, and slide `tests_cursor` (Mods moved from the plain-slide
  test to the zoom-back test; Extras takes its place in the plain slide). New test
  `mods_tile_opens_mods_and_back_returns_to_it`.
- `crates/hst/src/play/main_menu/tests/look_settings.rs` (`every_menu_grows_with_menu_size`): for the Join by code keys page, drawn over
  the home, the median word size now leaves out the home's own words under the keys. Removing the Mods pill had moved
  the median from one glyph class to another at 16:9 Menu Size 1.3 to 1.4 (both 27.3). This is an artifact of the
  statistic, not a change to the UI.

## Checked

- `tools/check.sh -p hst main_menu`: 622 tests pass.
- Live shots (`HST_MENU=main`, `HST_KEYS`) in `context/m209/`: the Mods card sits bottom right with its subtitle, and
  no Mods pill is top right. Space opens Mods with the tile zooming into the title tab cleanly. Back lands on the Mods
  card.

## Not verified / not 1:1

- Front-end menu, ours to design (PLAN.md), so no comparison with the original is needed. No gameplay touched.
- Seen, not fixed (outside this task): `HST_MENU=main-mods` and `main-extras` pick the row index before saves load, so
  with a Continue tile the highlight lands one row early (main-mods showed Find a lobby).
- `online/settings.rs` `under_code` falls back to Join by code when there is no opener. That is now not on the home, so
  the index is 0 (Match). Harmless.
