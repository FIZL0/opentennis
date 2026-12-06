# B953 — CI: `pages.yml` on main red (clippy)

Cause: `ci / test` runs `cargo clippy --workspace --all-targets -- -D warnings`; the F90 cup-roster test helper
(`crates/hst/src/play/main_menu/tests/tour_roster.rs`) built `Menu::default()` and then assigned `grid`, which trips
`clippy::field_reassign_with_default`.

- Before: `cargo clippy -p hst --all-targets -- -D warnings` on main's code → `tour_roster.rs:8:5: error: field
  assignment outside of initializer…`, "could not compile `hst` (bin "hst" test)".
- Fix: initialise with `Menu { grid: Grid::fit(16.0 / 9.0), ..Default::default() }`.
- After: the same clippy command, and CI's whole `cargo clippy --locked --workspace --all-targets -- -D warnings`, exit 0; `tools/check.sh -p hst tour_roster` → 8 tests pass.

## Not verified / not 1:1

- The CI run itself (only the runner's merge gate and the next push run it); test-only change, no gameplay impact.
