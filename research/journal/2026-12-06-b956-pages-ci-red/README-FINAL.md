# B956: CI pages.yml red on main

The `pages.yml` workflow failed on main after F85 (Daily challenge name prompt). The cause was a clippy lint in a
test, and the fix is already on main, so this task adds no code.

## What failed

- Run 47610227261 on d500bea1 (F85): `ci / test` failed on clippy `field_reassign_with_default` at
  `crates/hst/src/play/main_menu/daily_challenge/tests_name.rs:17` (`cfg.name = ...` after `Online::default()`).

## Reproduced

- In a detached scratch worktree at d500bea1, `cargo clippy --locked -p hst --all-targets -- -D warnings` fails with
  exactly that error at tests_name.rs:17:5.

## Fix

- Already on main via T45: b797ef0a sets the name in the struct literal (`Online { name, ..Default::default() }`).
- 614e3f9f removed the unused `touch_act` that broke the wasm web check. It also parked the earlier B956 attempt.
- This task's branch adds no code.
- The old wip/B956 branch is obsolete: its diff against today's main would revert unrelated clubhouse and contest
  work, so it was not reused.

## Verified on main c9650237

- `cargo clippy --locked --workspace --all-targets -- -D warnings` (the CI command) passes.
- `CARGO_TARGET_DIR=target-wasm cargo check -p hst --target wasm32-unknown-unknown --release --features ship` passes
  with no warnings.

## Not verified / not 1:1

- On GitHub, `pages.yml` run 47616356451 on c9650237 shows `ci / test`, `ci / deny` and `ci / ios-source` as success
  (build/deploy skipped). The CI test step (`cargo test --locked -p hst-sim -p hst-data`) passes locally too.
- The wip/B956 branch was not rebased (it would revert other work), and the full `tools/gate.sh` was left to the
  runner's merge gate.
- Nothing gameplay-related, so no 1:1 check applies.
