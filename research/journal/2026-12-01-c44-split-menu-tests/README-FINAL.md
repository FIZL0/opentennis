# C44: split main_menu/tests.rs

`tests.rs` (1688 lines) is now the shared helpers (`press`, `fake_mod`, `add_com`, `hits_chars`) plus `tests/`:
`online_store`, `look_settings`, `com_picks`, `setup_pickers`, `devices`, `layout`, `roster_mods`, `hands_pads`.
Tests moved verbatim (only `super::` paths gained one level); 58 tests before and after, `main_menu` filter passes.
Open tasks' files narrowed: B799 → `tests/com_picks.rs`, F31 → `tests/devices.rs`, F32b → `tests/setup_pickers.rs`.

## Not verified / not 1:1

none
