# C41: main_menu.rs split

Moved with no behaviour change (6010 → 2001 lines in `main_menu.rs`): `main_menu/tests.rs` (tests), `menu_impl.rs`
(`impl Menu`, methods now `pub(super)`), `step_sys.rs` (step system), `render.rs` (draw/grow/snap), `setup.rs`
(sheet/text loading and `setup`). Open tasks that named `main_menu.rs` now name `menu_impl.rs` (plus `tests.rs` where
they test `main_menu`; F47 also `render.rs`). `tools/check.sh -p hst main_menu`: 387 passed; clippy clean.

## Not verified / not 1:1

none
