# tools/slot.sh — sourced by tools/check.sh and tools/gate.sh: a test slot (one of HST_CHECK_SLOTS flock'd slots shared
# by main and every worktree) and how many compilers a build in it may run at once. Cwd: the checkout's root.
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
# take_slot: holds a slot on fd 9 until the shell exits; 1 (with why printed) when none comes free
take_slot() {
  local waited=0 h
  until grab; do
    h=$(holders)
    if [ -n "$h" ] && [ "$(awk '$1 ~ /^sccache/ { print $3 }' <<<"$h" | sort -u | wc -l)" -ge "$n" ]; then
      echo "CHECK FAILED: sccache holds every test slot lock (it inherited one from an old check.sh and never exits):"
      echo "$h"; echo "fix: sccache --stop-server; sccache --start-server (from a shell holding no lock), then rerun"; return 1
    fi
    if [ "$waited" -ge "${HST_CHECK_WAIT:-3600}" ]; then
      echo "CHECK FAILED: no free test slot after ${waited}s (HST_CHECK_WAIT); holders (command, pid, lock):"
      echo "${h:-(lslocks shows none)}"; return 1
    fi
    [ "$waited" = 0 ] && echo "waiting for a test slot (all $n busy, up to ${HST_CHECK_WAIT:-3600}s)" >&2
    sleep 5; waited=$((waited + 5))
  done
}
# T131: the share above counts only the slots, not what else holds memory (the sessions, PCSX2, an installer or
# browser on the desktop, a build outside any slot): with 30 GB total but ~7 GB free, three compilers of ~3 GB took
# MemAvailable under the runner's [run] min_free_mem_gb (HST_CHECK_MEM_FLOOR, default 4) and its guard SIGKILLed the
# run's biggest process, the gate's hst-base rustc, on the first try and on the rebuild (B974's merge, 2026-12-07).
# So a build waits (bounded, HST_CHECK_MEM_WAIT s) until one compiler fits over that floor and then runs only as many
# compilers as the memory free right now holds, never more than its share.
mem_free_gb() { awk '/^MemAvailable:/ { g = int($2 / 1048576) } END { print g + 0 }' /proc/meminfo 2>/dev/null || echo 0; }
mem_floor=${HST_CHECK_MEM_FLOOR:-$(sed -nE 's/^min_free_mem_gb *= *([0-9]+).*/\1/p' runner.toml 2>/dev/null | head -1)}
mem_floor=${mem_floor:-4}
# T147: the hst-play test binary's heavy turns wait for this floor too (heavy_tests.rs).
export HST_CHECK_MEM_FLOOR=$mem_floor
wait_for_memory() {
  local need=$(( ${HST_CHECK_JOB_GB:-3} + mem_floor )) w=0
  while [ "$(mem_free_gb)" -lt "$need" ] && [ "$w" -lt "${HST_CHECK_MEM_WAIT:-300}" ]; do sleep 5; w=$((w + 5)); done
}
fit_jobs() {
  local fit=$(( ($(mem_free_gb) - mem_floor) / ${HST_CHECK_JOB_GB:-3} ))
  [ "$fit" -ge 1 ] || fit=1
  [ "$build_jobs" -le "$fit" ] || build_jobs=$fit
}
# Slots that read MemAvailable at the same moment would each count the same free memory as theirs. So the reading
# and the build's start are taken under one more lock (fd 8), held HST_CHECK_ADMIT_HOLD s (default 30) after the
# build starts, so the next slot's reading already sees this build's compilers. admit_run CMD...: runs CMD that way, with
# CARGO_BUILD_JOBS set to the compilers that fit (so CMD passes no -j).
admit_run() {
  local pid rc
  exec 8>"$lock.admit"; flock -w "${HST_CHECK_MEM_WAIT:-300}" 8
  wait_for_memory; fit_jobs
  CARGO_BUILD_JOBS=$build_jobs "$@" 8>&- 9>&- & pid=$!
  timeout "${HST_CHECK_ADMIT_HOLD:-30}" tail --pid="$pid" -f /dev/null 2>/dev/null
  exec 8>&-
  wait "$pid"; rc=$?
  return $rc
}
