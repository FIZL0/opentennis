# C43 split menu_impl.rs
Moved the per-screen step functions out of `menu_impl.rs` into `menu_main_step`, `menu_assign_step`, `menu_chars_step`, `menu_confirm_step` and `menu_match`. No code changed: a sorted line diff of the move shows only the new `mod` and doc lines. F30, B799, F31 and F32b now name the new files.

## Not verified / not 1:1
none
