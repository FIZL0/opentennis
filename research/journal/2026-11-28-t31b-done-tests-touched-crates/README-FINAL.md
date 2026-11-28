# T31b — Slots test only what they touched

## What changed

- `tools/done.sh` in a worktree: `tools/audit.sh`, `tools/patches.py`, then `tools/check.sh -p <crate> …` only for
  the crates whose files under `crates/<crate>/` differ from the merge base with main (committed, uncommitted and new
  untracked files). No crate touched: prints `tests: no crate touched (the merge gate runs them all)` and runs no
  tests. Same with `--blocked`. No clippy or web build there: the runner's merge gate (`[run] test` =
  `tools/gate.sh`, T31a) runs everything on the merge.
- In the main checkout, where no merge gate follows, done.sh still runs all of `tools/gate.sh`. `--spec` unchanged.
- AGENT.md (*Cheap context*, Tests), PLAN.md (*Continue*), `tools/runner-prompt.md` and done.sh's header say so;
  done.sh's usage message prints header lines 2–9.

## Checked

- Crate detection: a scratch edit in hst-data plus a new file in hst-sim listed exactly `hst-data`, `hst-sim`.
- `cargo test -p hst-gltf --no-run` built one test executable (hst-gltf's own unittests): no other crate's test
  binaries.
- Several `-p` flags pass through `tools/check.sh` unchanged: `tools/check.sh -p hst-gltf -p hst-data` → 47 tests
  passed.

## Not verified / not 1:1

- Another crate's broken test being caught by the merge gate was not exercised end to end here: that is T31a's gate,
  unchanged by this task.
- Changes only to the root `Cargo.toml`, `Cargo.lock` or `third_party/` run no tests in done.sh (no `crates/` dir
  touched); the merge gate covers them.
- The sim's float lint (clippy's `float_arithmetic`) now runs only in the merge gate's clippy step, not in a
  worktree's done.sh, as the task asks (done.sh keeps audit, patches and the touched crates' tests).
- No game behaviour involved.
