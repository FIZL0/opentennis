#!/usr/bin/env bash
# Quiet `cargo test` for agents: tools/check.sh [cargo test args, e.g. -p hst-sim --test flights].
# Passing: one line. Build error: the error lines only. Failing tests: their panic messages only.
# Every line cut to 300 chars, at most 60 lines. Full output: context/notes/check.log (a worktree: check.<dir>.log).
cd "$(dirname "$(realpath "$0")")/.." || exit 1
# T129: one log per checkout. context/ is a link to the main checkout's, so with one shared name a slot's or the merge
# gate's run read another checkout's log (the kill check, the failure summary) while that one was still writing it
if [ "$(git rev-parse --git-dir)" = "$(git rev-parse --git-common-dir)" ]; then log=context/notes/check.log
else log="context/notes/check.$(basename "$PWD").log"; fi
mkdir -p context/notes
# HST_CHECK_SLOTS test runs at once across main and every worktree (default 3: 30 GB RAM fits three Bevy links; more swaps), each capped to its share of the
# cores: five uncapped at once (each using every core) took ~30 min apiece, one at a time left cores idle
# during links and long single-threaded tests
n=${HST_CHECK_SLOTS:-3} jobs=$(( $(nproc) / ${HST_CHECK_SLOTS:-3} )); [ "$jobs" -ge 1 ] || jobs=1
# T46: and to its share of the RAM. A big crate's rustc holds ~3 GB (hst-base's lib and its test build), so five of
# them per slot came to ~45 GB across three slots on a 30 GB machine; the runner's memory guard ([run]
# min_free_mem_gb) then SIGKILLed the biggest one, a gate's hst-base rustc, and the gate failed with nothing but
# "could not compile" (B945, 2026-12-06). build_jobs: rustc processes at once, at most RAM / slots / HST_CHECK_JOB_GB
build_jobs=$(( $(awk '/^MemTotal:/ { print int($2 / 1048576) }' /proc/meminfo 2>/dev/null || echo 0) / n / ${HST_CHECK_JOB_GB:-3} ))
[ "$build_jobs" -ge 1 ] || build_jobs=1; [ "$build_jobs" -le "$jobs" ] || build_jobs=$jobs
lock="$(git rev-parse --git-common-dir)/check.lock"
# T7: the wait for a slot is bounded (HST_CHECK_WAIT seconds, default 3600) and gives up at once when sccache holds
# every slot (a server started by a cargo that inherited fd 9, before the 9>&- below: it never lets go)
grab() { for i in $(seq 0 $((n - 1))); do exec 9>"$lock.$i"; flock -n 9 && return 0; done; exec 9>&-; return 1; }
holders() { lslocks -n -o COMMAND,PID,PATH 2>/dev/null | awk -v l="$lock." 'index($3, l) == 1 { print $1, $2, $3 }'; }
waited=0
until grab; do
  h=$(holders)
  if [ -n "$h" ] && [ "$(awk '$1 ~ /^sccache/ { print $3 }' <<<"$h" | sort -u | wc -l)" -ge "$n" ]; then
    echo "CHECK FAILED: sccache holds every test slot lock (it inherited one from an old check.sh and never exits):"
    echo "$h"; echo "fix: sccache --stop-server; sccache --start-server (from a shell holding no lock), then rerun"; exit 1
  fi
  if [ "$waited" -ge "${HST_CHECK_WAIT:-3600}" ]; then
    echo "CHECK FAILED: no free test slot after ${waited}s (HST_CHECK_WAIT); holders (command, pid, lock):"
    echo "${h:-(lslocks shows none)}"; exit 1
  fi
  [ "$waited" = 0 ] && echo "waiting for a test slot (all $n busy, up to ${HST_CHECK_WAIT:-3600}s)" >&2
  sleep 5; waited=$((waited + 5))
done
export RUST_TEST_THREADS=${RUST_TEST_THREADS:-$jobs}
# cargo never deletes stale artifacts (target/ reached 230 GB, 1.2 TB across the slots): any target dir of this
# checkout (target/, target-wasm/, ...) past HST_TARGET_CAP_GB is started over; sccache makes the rebuild cheap.
# cargo clean waits on cargo's own build lock, so it never pulls files from under a running build.
# ponytail: whole-dir wipe, cargo-sweep by age if the rebuilds get annoying
# Incremental caches (about half of it, only our own crates) go first: a full wipe rebuilds all of Bevy, which
# misses sccache in every worktree (the patched path crates in third_party/ give Bevy a per-checkout hash).
# T13: our crates bake their checkout's absolute path in at compile time (env!("CARGO_MANIFEST_DIR"): the disc,
# fixtures/), and cargo doesn't rebuild a crate whose checkout moved with its target/ (its fingerprints are
# relative). The merge worktree moving from ~/repos/opentennis-slots to agent-runner's home kept a hst-data
# pointing at the old folder until hst-data's own sources changed, and every disc test failed in the gate.
# target/.checkout remembers where the build was made; once it differs (or, with no stamp yet, the newest hst-data
# names another folder) the workspace's own crates are cleaned, dependencies kept.
moved_checkout() {
  local here stamp=target/.checkout lib was
  here=$(pwd -P)
  [ -d target ] || { mkdir -p target; echo "$here" >"$stamp"; return; }
  if [ -f "$stamp" ]; then
    was=$(cat "$stamp")
  else
    lib=$(ls -t target/debug/deps/libhst_data-*.rlib 2>/dev/null | head -1)
    was=$here
    [ -n "$lib" ] && ! grep -qaF "$here/crates/hst-data" "$lib" && ! grep -qaF "$PWD/crates/hst-data" "$lib" && was="(another folder)"
  fi
  if [ "$was" != "$here" ]; then
    echo "checkout moved ($was → $here): rebuilding our own crates" >&2
    local pkgs
    pkgs=$(cargo metadata -q --no-deps --format-version 1 9>&- | python3 -c 'import json,sys; print(" ".join("-p " + p["name"] for p in json.load(sys.stdin)["packages"]))')
    # shellcheck disable=SC2086
    cargo clean -q $pkgs 9>&- || return
  fi
  echo "$here" >"$stamp"
}
over() { [ -d "$1" ] && [ "$(du -s --block-size=1G "$1" | cut -f1)" -gt "${HST_TARGET_CAP_GB:-120}" ]; }
for t in target target-*; do
  over "$t" && { echo "$t over ${HST_TARGET_CAP_GB:-120} GB, dropping incremental caches"
    find "$t" -maxdepth 3 -type d -name incremental -prune -exec rm -rf {} +; }
  over "$t" && { echo "$t still over, cleaning it"; cargo clean -q --target-dir "$t" 9>&-; }
done
moved_checkout
# T47: one sccache server is shared by every checkout's builds, and the first cargo to compile starts it with its
# own environment. Started from an agent session (AGENT_RUNNER=1 + CLAUDE_CODE_SESSION_ID), the runner's
# end_orphans ended it once that session exited (2026-12-06), and every other build's cacheable compiles failed
# with "server shut down unexpectedly"; started from here it also kept TMPDIR in one worktree's target/test-tmp.
# So the server is started from here first: detached (setsid, cwd /, no lock fd), without those variables, and
# with SCCACHE_IDLE_TIMEOUT=0 so it never exits on its own. A running server that carries them is swapped for a
# clean one only while nothing compiles through it (no sccache client running), so no build loses a compile.
sccache_tainted() { tr '\0' '\n' <"/proc/$1/environ" 2>/dev/null | grep -qE '^(TMPDIR=|CLAUDE_CODE_SESSION_ID=|AGENT_RUNNER=1$)'; }
shared_sccache() {
  [ "${RUSTC_WRAPPER##*/}" = sccache ] && command -v sccache >/dev/null || return 0
  local pids pid
  pids=$(pgrep -u "$(id -u)" -fx '\S*sccache')
  for pid in $pids; do
    sccache_tainted "$pid" || return 0
  done
  if [ -n "$pids" ]; then
    pgrep -u "$(id -u)" -f '^\S*sccache \S' >/dev/null && return 0
    echo "restarting the shared sccache server outside any session (it carried a session's environment)" >&2
    sccache --stop-server >/dev/null 2>&1 9>&-
  fi
  (cd / && env -u AGENT_RUNNER -u CLAUDE_CODE_SESSION_ID -u TMPDIR -u SCCACHE_STARTUP_NOTIFY SCCACHE_IDLE_TIMEOUT=0 \
    setsid sccache --start-server) </dev/null >/dev/null 2>&1 9>&- || true
}
shared_sccache
# 9>&-: cargo mustn't inherit the lock, or the sccache server it starts holds it forever
# The netplay match tests (two-to-four Apps playing thousands of ticks, minutes each) are skipped unless asked for:
# HST_NETPLAY=1, or a test filter naming netplay/rollback/synctest. Touch netplay, net or the snapshot → run them.
args=("$@")
if [ -z "$HST_NETPLAY" ] && [[ "$*" != *netplay* && "$*" != *rollback* && "$*" != *synctest* ]]; then
  [[ " $* " == *" -- "* ]] || args+=(--)
  args+=(--skip play::netplay::tests::matches)
fi
# T5: a test whose disc or context/ recording is missing fails instead of passing without checking anything
# (hst_data::fixture); HST_REQUIRE_DISC=0 for a checkout without them
export HST_REQUIRE_DISC=${HST_REQUIRE_DISC-1}
# T28: the tests' scratch files (temp_dir(): voice packs of ~200 MB, disc links, mod packages) go under this
# checkout's target/, not /tmp: /tmp is a quota-limited tmpfs that the session scratchpads fill, and three tests
# failed on "Disk quota exceeded" in the gate. A crashed test's leftovers go with the target/ cap above.
export TMPDIR="$PWD/target/test-tmp"
mkdir -p "$TMPDIR"
# every recording a test reads, for tools/context_prune.py (the main checkout's context/, which slots link to)
# nice: builds yield to the desktop and PCSX2
# T46: a compiler ended by a signal (the runner's memory guard or the kernel's OOM killer, never our code) before any
# test ran is built once more, the log of the first try kept beside the log; a test killed by a signal is a failure
# T129: under sccache (RUSTC_WRAPPER) the compiler is the sccache server's child, so cargo never sees the signal: the
# client prints "sccache: Compile terminated by signal 9" and exits with status 2, and the next "could not compile"
# names the crate. Matching only cargo's "(signal: …)" missed every such kill, so the rebuild below never ran (V9's gate)
killed() {
  grep -a "process didn't exit successfully: .*rustc .*(signal: " "$1" | sed -E 's/.*--crate-name ([^ ]+).*\(signal: ([^)]*)\).*/rustc for \1 ended by signal \2/'
  awk '/^sccache: Compile terminated by signal / { sig = $NF; next }
    sig != "" && match($0, /could not compile `[^`]+`( \([^)]*\))?/) {
      c = substr($0, RSTART + 19, RLENGTH - 19); sub(/`/, "", c); print "rustc for " c " ended by signal " sig; sig = "" }' "$1"
}
# before the rebuild, wait (bounded) until the memory the build gets is free again, and build with half the jobs
mem_free_gb() { awk '/^MemAvailable:/ { g = int($2 / 1048576) } END { print g + 0 }' /proc/meminfo 2>/dev/null || echo 0; }
wait_for_memory() {
  local need=$(( ${HST_CHECK_JOB_GB:-3} * 2 + 4 )) w=0
  while [ "$(mem_free_gb)" -lt "$need" ] && [ "$w" -lt "${HST_CHECK_MEM_WAIT:-300}" ]; do sleep 5; w=$((w + 5)); done
}
for try in 1 2; do
  nice -n 10 cargo test -j "$build_jobs" -q --message-format=short "${args[@]}" >"$log" 2>&1 9>&- && {
    echo "TESTS PASSED: $(grep -ao '[0-9]* passed' "$log" | awk '{s+=$1} END{print s+0}') tests"; exit 0; }
  [ "$try" = 1 ] && ! grep -q '^running [0-9]' "$log" && k=$(killed "$log" | sort -u | paste -sd ";" -) && [ -n "$k" ] || break
  cp "$log" "$log.killed"
  echo "$k (free memory ran low; first try's log: $log.killed): building once more" >&2
  wait_for_memory; build_jobs=$(( (build_jobs + 1) / 2 ))
done
if grep -q '^test result: FAILED' "$log"; then
  echo "TESTS FAILED (this is a test result, the build is fine):"
  awk '/^failures:$/{f++; next} f==1 && !/^note: run with/ && NF' "$log"
else
  echo "BUILD FAILED (treat this as a build failure, no tests ran):"
  grep -E '(^|: )error(\[E[0-9]+\])?:' "$log"
  killed "$log" | sort -u | sed 's/$/: free memory ran low (the runner'"'"'s min_free_mem_gb guard or the OOM killer), not a code error/'
fi | cut -c1-300 | head -60
echo "(full log: $log)"
exit 1
