# C50: split main_menu/home.rs

`home.rs` (1226 lines) lost its Menu impl (main_rows, main_at, after_match, after_result, the host-rematch flag) to
`home_flow.rs`, and its tests to `home_tests.rs` (a `#[path]` child module, so it still sees home's private items).
No behaviour change. No open task names home.rs now (B915a/b/c are no longer listed), so no `plan edit` was needed. Redone on current main after the first attempt failed lint on an unused import.

## Not verified / not 1:1
none
