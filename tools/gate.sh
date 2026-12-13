#!/usr/bin/env bash
# tools/gate.sh — T31a: every check a merge has to pass, in one call: the tests (tools/check.sh, whose failing-test
# lines `[run] failures` in runner.toml matches pass through unchanged), CI's clippy, and the browser build (tools/webcheck.sh).
# runner.toml's [run] test runs it on every merge; tools/done.sh runs it for a task.
# C56: the three run at the same time; exit 1 when any fails, after printing each failure's lines.
# C55: `tools/gate.sh --since BASE` (runner.toml [run] test_since) gates only the packages changed since BASE, the commit
# that last passed, plus every workspace package depending on them (tools/gate_since.py); nothing changed that cargo
# builds: nothing runs. A change that can reach everything (Cargo.lock, the gate's own scripts) runs the whole gate.
cd "$(dirname "$(realpath "$0")")/.." || exit 1
# B1155: a worktree (a runner's merge folder) has none of the main checkout's git-ignored shared data unless someone
# linked it: without the disc the disc tests fail and the merge is evicted for it (R25). Link each missing one from
# the main checkout (the first `git worktree list` entry); no disc there either: stop with the reason instead.
gate_links() {
  local main n
  main=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
  [ -n "$main" ] && [ "$(realpath "$main")" != "$(realpath .)" ] || return 0
  for n in "Hot Shots Tennis (USA).iso" fixtures context mods replacements; do
    [ -e "$n" ] && continue
    if [ -e "$main/$n" ]; then
      ln -sfn "$main/$n" "$n" && echo "gate: linked $n from $main"
    elif [ "$n" = "Hot Shots Tennis (USA).iso" ]; then
      echo "gate: no disc link and none in the main checkout ($main/$n): put the disc there to run the gate"; return 1
    fi
  done
}
gate_links || exit 1
pkgs=()
if [ "$1" = "--since" ]; then
  sel=$(tools/gate_since.py "$2") || { echo "gate: could not select packages since $2: running everything"; sel=FULL; }
  if [ "$sel" = FULL ] || [ -z "$2" ]; then :
  elif [ -z "$sel" ]; then echo "gate: no crate changed since $2: nothing to run"; exit 0
  else
    pkgs=($sel); echo "gate: since $2: ${pkgs[*]}"
  fi
fi
pargs=(); for p in "${pkgs[@]}"; do pargs+=(-p "$p"); done
# C56: the tests, clippy and the browser build run at the same time (they used to run one after another, each compiling
# hst: 8-14 min for a merge touching it). Each is a background job that takes its own test slot and memory admission
# (tools/slot.sh; none holds a slot while it waits for another, so gates can't deadlock each other), writes its report
# to a file, and the gate fails when any failed, printing every failure's lines. Clippy gets its own target dir:
# cargo holds a target dir's build lock for a whole run, so sharing target/ with the tests would serialize them again.
. tools/slot.sh
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
job_tests() { tools/check.sh "${pargs[@]}"; }
# T9: CI's clippy (ci.yml), warnings are errors, so a task can't land a warning that fails main's CI. It covers the
# sim's #![deny(clippy::float_arithmetic)] modules too (C2: float math through ps2::F / vu0::Vf)
job_clippy() {
  take_slot || return 1
  local out
  out=$(CARGO_TARGET_DIR=$PWD/target-clippy admit_run nice -n 10 cargo clippy -q --locked "${pargs[@]:---workspace}" --all-targets --message-format=short -- -D warnings 2>&1) || {
    grep -E '^(crates|tools|third_party)/.*(error|warning)|^error' <<<"$out" | grep -v 'could not compile' | head -30
    grep -q float_arithmetic <<<"$out" && echo "plain f32 arithmetic in a converted sim module: use ps2::F / vu0::Vf"
    echo "CLIPPY FAILED (same as CI's: cargo clippy --workspace --all-targets -- -D warnings)"; return 1; }
}
# B618: the browser build too (web-only breaks and warnings: a cfg'd-out user, a field only the web side names)
# (it checks hst only: skipped when hst is not among the changed packages and their dependents)
job_web() {
  if [ ${#pkgs[@]} -eq 0 ] || [[ " ${pkgs[*]} " == *" hst "* ]]; then
    take_slot || return 1
    admit_run nice -n 10 tools/webcheck.sh
  fi
}
pids=(); names=(tests clippy web)
for j in tests clippy web; do ( job_$j ) >"$d/$j.log" 2>&1 9>&- & pids+=($!); done
rc=0
for i in 0 1 2; do
  wait "${pids[$i]}" || { rc=1; echo "gate: ${names[$i]} failed:"; cat "$d/${names[$i]}.log"; }
done
[ $rc = 0 ] || exit 1
