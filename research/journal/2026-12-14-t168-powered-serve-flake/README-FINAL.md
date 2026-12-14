# T168: powered_serve_lands_in flake

## Problem

`play::mod_match::tests::powered_serve_lands_in` failed under load in B1159a's merge gate and passed when run alone.

## Cause

The test checked that no shot table was generated while its bot match played, by comparing a process-wide counter (a static count of tables generated, in `crates/hst-play/src/play/mod_match.rs`) before and after the play loop.

Cargo runs tests in one process on parallel threads. Other tests that set up their own mod matches at the same time also generate tables (for example `preset_shots_land_in`), so they bumped the counter during this test's loop. Under load the set-ups overlap more, so the test failed only then.

Not the cause: no wall-clock, port or file race. The sim loop is fixed-step, and the temp mod dir is per-pid and per-test name.

## Fix

- The static is now a log of the generated tables' cache keys (character, table name, power bits, arc bits).
- A test helper `built_for(mod, from)` returns only the keys logged since the snapshot whose power/arc pair is one of this mod's own shaped classes.
- `powered_serve_lands_in` and `preset_shots_land_in` (same pattern, same race) both use it.
- No timeout was widened.

## Verified

- `tools/check.sh -p hst-play mod_match`: 11 tests passed, run in parallel.

## Not verified / not 1:1

- The gate failure itself was not reproduced: the original log wasn't kept, so the cause is deduced from the code.
- Test-only change; there is no gameplay behaviour to compare against the original.
