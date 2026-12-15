# C55 faster merge gate

`tools/gate.sh --since BASE` gates only the packages changed since BASE plus their workspace dependents
(`tools/gate_since.py`, cargo metadata): check.sh `-p …`, clippy `-p …`, webcheck only when `hst` is in the set. No
package changed (docs/plan/research only): nothing runs. Cargo.lock, root manifest, the gate's own scripts or a file
outside every package: whole gate. runner.toml `[run] test_since` set; `full_every_hours = 24` keeps a daily full gate.

## Not verified / not 1:1
- The runner's merge path (`{base}` substitution, daily full run) was not run end to end here; the selector was run
  against real history (HEAD~5 → hst, hst-base, hst-play) and the no-change case. Gate time drop in run.log unmeasured.
