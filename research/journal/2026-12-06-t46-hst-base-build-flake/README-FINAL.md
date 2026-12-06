# T46: hst-base build flake under load

## Problem

Test `hst-base build` failed in B945's merge gate (2026-12-06) and passed when run alone.
The task: make it robust by removing what it races, not by widening a timeout.

## What failed

It was not a test failure. The gate output (`context/notes/gates/bfc0e107…failed`) reads
`BUILD FAILED … error: could not compile \`hst-base\` (lib)` with no compiler error under it.

## Timeline (`context/notes/run.log`)

- 09:00:32 B945 merged ahead in the merge2 worktree; its gate ran beside B951's gate in merge.
- 09:02:01 `memory: 3.6 GB free, under [run] min_free_mem_gb (4 GB)`.
- 09:02:02 the runner's memory guard (agent-runner `memory_watch` / `mem_hogs`) SIGKILLed
  the run's biggest process (3.0 GB): rustc `--crate-name hst_base` in merge2.
- 09:02:36 gate failed.

The incremental dir `merge2/target/debug/incremental/hst_base-…` held an unfinished
`-working` session last written 09:01:58, which fits the kill. No kernel OOM, no coredump.

At 08:58:57 the runner's `end_orphans` had ended the shared sccache server, started by a
finished session. Other builds then printed "server looks like it shut down unexpectedly,
compiling locally". That is a graceful fallback, not this failure. Filed as T47.

## Cause

`tools/check.sh` sized its 3 test slots by cores only: 16 / 3 = 5 parallel rustc jobs per
slot. The hst-base lib and test-build rustc each hold about 3 GB. Three slots × 5 jobs could
need about 45 GB on a 30 GB machine, before sessions and the desktop. The runner then killed
the biggest process.

check.sh's error grep only shows `error:` lines, so the cause line `(signal: 9, SIGKILL)` was
hidden.

## Fix (`tools/check.sh`)

1. `cargo -j` is now `min(cores/slots, RAM GB / slots / HST_CHECK_JOB_GB)`, default
   `HST_CHECK_JOB_GB` = 3. On this machine that is 3 instead of 5.
   `RUST_TEST_THREADS` is unchanged (still the core share).
2. If a rustc (not a test binary) is ended by a signal before any test runs, check.sh names
   the crate and signal, keeps the first log as `context/notes/check.log.killed`, and builds
   once more (cargo resumes incrementally). A second kill, or a test killed by a signal, still
   fails. BUILD FAILED output now names the killed rustc and says it is low memory, not a
   code error.

## Verification

- Reproduced cargo's output for a SIGKILLed rustc with a wrapper on a scratch crate: the same
  "could not compile" plus `Caused by … (signal: 9, SIGKILL: kill)`.
- Exercised the retry-then-pass and kill-twice paths with a fake cargo on PATH.
- Real `tools/check.sh -p hst-base handshake` passes.

## Not verified / not 1:1

- The actual memory pressure of two gates plus sessions could not be reproduced on demand.
  The memory-sized job count is shown by arithmetic, not by a loaded rerun.
- The rebuild-once stays as a fallback if the desktop or other apps eat the margin.
  The runner's guard lives in agent-runner, outside this repo.
- Nothing game-related, so no 1:1 comparison applies.
