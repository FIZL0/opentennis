#!/usr/bin/env bash
# tools/gate.sh — T31a: every check a merge has to pass, in one call: the tests (tools/check.sh, whose failing-test
# lines `[run] failures` in runner.toml matches pass through unchanged), then CI's clippy, then the browser build
# (tools/webcheck.sh). runner.toml's [run] test runs it on every merge; tools/done.sh runs it for a task. Stops at the
# first that fails; exit 1 then.
cd "$(dirname "$(realpath "$0")")/.." || exit 1
tools/check.sh || exit 1
# T131: clippy and the browser build compile the workspace again, so they take a test slot too and run only as many
# compilers as its share and the free memory allow (tools/slot.sh). Uncapped (cargo's default: one per core) they
# ran 16 compilers beside the other slots' test builds, outside the slot count, and the runner's memory guard killed
# whichever compiler was biggest, such as a gate's hst-base. fd 9 (the slot lock) stays out of cargo and sccache.
. tools/slot.sh
take_slot || exit 1
wait_for_memory; fit_jobs
export CARGO_BUILD_JOBS=$build_jobs
# T9: CI's clippy (ci.yml), warnings are errors, so a task can't land a warning that fails main's CI. It covers the
# sim's #![deny(clippy::float_arithmetic)] modules too (C2: float math through ps2::F / vu0::Vf)
out=$(nice -n 10 cargo clippy -q --locked --workspace --all-targets --message-format=short -- -D warnings 2>&1 9>&-) || {
  grep -E '^(crates|tools|third_party)/.*(error|warning)|^error' <<<"$out" | grep -v 'could not compile' | head -30
  grep -q float_arithmetic <<<"$out" && echo "plain f32 arithmetic in a converted sim module: use ps2::F / vu0::Vf"
  echo "CLIPPY FAILED (same as CI's: cargo clippy --workspace --all-targets -- -D warnings)"; exit 1; }
# B618: the browser build too (web-only breaks and warnings: a cfg'd-out user, a field only the web side names)
nice -n 10 tools/webcheck.sh 9>&- || exit 1
