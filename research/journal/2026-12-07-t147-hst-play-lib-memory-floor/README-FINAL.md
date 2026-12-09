# T147 — `hst-play --lib` failed under load in M213's merge gate

## Finding

- The gate failure (`context/notes/gates/8f6d575a…failed`, run.log 2026-12-07T12:02:35) was not a test failing.
  agent-runner's memory guard ended the run's biggest process, the hst_play test binary at 1.2 GB. The machine had
  3.7 GB free, under `[run] min_free_mem_gb` (4 GB), while other slots' builds were using memory. The gate reported
  this as "BUILD FAILED". The rerun passed (12:38).
- T132–T140 each checked the test that was blamed. None of them grows.
- What it raced: the machine's free memory, which is shared with other slots. The heavy-turn budget (T123
  `heavy_tests`, 1200 MB) counts only the test binary's own heavy tests. So it kept starting 300–1200 MB tests while
  the machine was already near the floor.

## Change

- `crates/hst-play/src/play/heavy_tests.rs`: a heavy turn now also waits until MemAvailable holds the turn's size plus
  the runner's floor. Turns given in the last 5 s count as taken, because their tests haven't built their memory yet.
  It re-checks every 250 ms with the turns' lock released. It gives up after `HST_TEST_MEM_WAIT` s (default 300) and
  runs anyway, so a small machine still runs its tests. Where there is no reading (not Linux), it does not wait.
- `tools/slot.sh` exports `HST_CHECK_MEM_FLOOR`, the floor it already reads from runner.toml (default 4 GB), so the
  tests use the same floor as the build admission (T131).
- New test: `heavy_turns_leave_the_floor_free`.

## Checks

- `tools/check.sh -p hst-play`: 361 tests pass in 53 s (no wait, with about 14 GB free).
- With `HST_CHECK_MEM_FLOOR=64 HST_TEST_MEM_WAIT=3` (machine looks short): the snapshot module passes 13/13 in 28 s.
  The bounded wait goes ahead.
- clippy clean.

## Not verified / not 1:1

- No gameplay change. There is nothing to check against the original; this is test harness only.
- merge2's exact memory pressure was not reproduced. The wait only covers the heavy tests' start. Memory that other
  processes take after a turn is given, or the light tests' own growth, can still push the machine under the floor.
  The guard then still ends the biggest process. That is not a code error in this repo.
- The gate reporting a killed test binary as "BUILD FAILED", and filing a task for each running test, is
  agent-runner's behaviour and sits outside this repo.
- The 5 s a new heavy test is counted as taken (its memory not yet built) is an estimate, not measured per test.
- The memory wait is bounded (`HST_TEST_MEM_WAIT`, 300 s, counted from when the turn fits the budget); on a machine that stays short past that the tests run as before.
