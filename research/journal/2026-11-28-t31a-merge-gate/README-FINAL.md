# T31a: the merge gate runs everything

The runner's merge gate used to run only `tools/check.sh`, so a clippy or wasm-only break could reach main.
Now one script runs all three checks in order.

## What changed

- New `tools/gate.sh`: runs `tools/check.sh`, then the clippy step `done.sh` used to run
  (`cargo clippy --locked --workspace --all-targets -- -D warnings`, same filtered messages, same
  `CLIPPY FAILED` line), then `tools/webcheck.sh`. It stops at the first failure and exits 1.
- `tools/done.sh` now runs `tools/audit.sh && tools/patches.py && tools/gate.sh` instead of
  check.sh + clippy + webcheck, so no check is lost.
- `runner.toml`: `[run] test = "tools/gate.sh"`. `retest` stays `tools/check.sh -- --exact {names}`.
  `untested` gains `!tools/gate.sh` and `!tools/webcheck.sh` next to `!tools/check.sh`, so a change to
  any of them gets tested.

## Checked

- A clippy-only warning (clone on an i32) in `crates/hst-data/src/lib.rs`, with check.sh stubbed out:
  gate.sh printed the clippy error and `CLIPPY FAILED`, exit 1, after 19 s.
- A wasm32-only unused variable and function: gate.sh printed both warnings and `WEB CHECK FAILED`, exit 1.
- A failing test (`assert_eq!(1, 2)`) through the full gate.sh: printed `TESTS FAILED…` and
  `---- t31a_probe_fails stdout ----`, which matches the `[run] failures` pattern `^---- (\S+) stdout ----`.
- All probes were reverted.

## Not verified / not 1:1

We have not watched a real runner merge use gate.sh. That happens on the first merge after this lands.
Nothing else: this is tooling, with no game behaviour to match.
