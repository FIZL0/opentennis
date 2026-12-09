# C47 — split online.rs

`online.rs` (4986 lines) is now 2618. Moved with no behaviour change (only `super::` paths and visibilities adjusted):

- `online/draw.rs`: layout, panels, popups, status line, the Online lobby's title reach.
- `online/events.rs`: the network's events into the menu (`pasted`, `heard`, `settle*`, mod asks and downloads).
- `online/tests.rs`, `back_pill_tests.rs`, `back_pill_local_tests.rs`: the three test modules.

Check: a sorted-line diff of old vs new files differs only in `super::` prefixes; `tools/check.sh -p hst online` 132 pass.

Open tasks narrowed with `plan edit`: B911, M210, B910, B912, B913 no longer name `online.rs`. B907 and B908 keep it
(they change the lobby's enter/back flow, which stays in `online.rs`).

## Not verified / not 1:1

none
