#!/usr/bin/env bash
# tools/gate.sh — T31a: every check a merge has to pass, in one call: the tests (tools/check.sh, whose failing-test
# lines `[run] failures` in runner.toml matches pass through unchanged), then CI's clippy, then the browser build
# (tools/webcheck.sh). runner.toml's [run] test runs it on every merge; tools/done.sh runs it for a task. Stops at the
# first that fails; exit 1 then.
# C55: `tools/gate.sh --since BASE` (runner.toml [run] test_since) gates only the packages changed since BASE, the commit
# that last passed, plus every workspace package depending on them (tools/gate_since.py); nothing changed that cargo
# builds: nothing runs. A change that can reach everything (Cargo.lock, the gate's own scripts) runs the whole gate.
cd "$(dirname "$(realpath "$0")")/.." || exit 1
pkgs=()
if [ "$1" = "--since" ]; then
  sel=$(tools/gate_since.py "$2") || { echo "gate: could not select packages since $2: running everything"; sel=FULL; }
  if [ "$sel" = FULL ] || [ -z "$2" ]; then :
  elif [ -z "$sel" ]; then echo "gate: no crate changed since $2: nothing to run"; exit 0
  else
    pkgs=($sel); echo "gate: since $2: ${pkgs[*]}"
  fi
fi
if [ ${#pkgs[@]} -gt 0 ]; then
  pargs=(); for p in "${pkgs[@]}"; do pargs+=(-p "$p"); done
  tools/check.sh "${pargs[@]}" || exit 1
else
  tools/check.sh || exit 1
fi
# T131: clippy and the browser build compile the workspace again, so they take a test slot too and run only as many
# compilers as its share and the free memory allow (tools/slot.sh). Uncapped (cargo's default: one per core) they
# ran 16 compilers beside the other slots' test builds, outside the slot count, and the runner's memory guard killed
# whichever compiler was biggest, such as a gate's hst-base. fd 9 (the slot lock) stays out of cargo and sccache.
. tools/slot.sh
take_slot || exit 1
# T9: CI's clippy (ci.yml), warnings are errors, so a task can't land a warning that fails main's CI. It covers the
# sim's #![deny(clippy::float_arithmetic)] modules too (C2: float math through ps2::F / vu0::Vf)
out=$(admit_run nice -n 10 cargo clippy -q --locked "${pargs[@]:---workspace}" --all-targets --message-format=short -- -D warnings 2>&1) || {
  grep -E '^(crates|tools|third_party)/.*(error|warning)|^error' <<<"$out" | grep -v 'could not compile' | head -30
  grep -q float_arithmetic <<<"$out" && echo "plain f32 arithmetic in a converted sim module: use ps2::F / vu0::Vf"
  echo "CLIPPY FAILED (same as CI's: cargo clippy --workspace --all-targets -- -D warnings)"; exit 1; }
# B618: the browser build too (web-only breaks and warnings: a cfg'd-out user, a field only the web side names)
# (it checks hst only: skipped when hst is not among the changed packages and their dependents)
if [ ${#pkgs[@]} -eq 0 ] || [[ " ${pkgs[*]} " == *" hst "* ]]; then admit_run nice -n 10 tools/webcheck.sh || exit 1; fi
