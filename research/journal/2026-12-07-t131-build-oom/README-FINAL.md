# T131 — hst-base build killed for memory in merge gates

## What it raced

Not time, ports or files: memory used by other processes. agent-runner's memory guard (`[run] min_free_mem_gb` = 4) SIGKILLs the run's biggest process whenever MemAvailable < 4 GB. `run.log` shows it ending hst-base/hst/hst_play rustc a dozen times on 2026-12-07 (e.g. 11:26, 11:32, 11:39), each with 3.5–4.0 GB left.

`tools/check.sh` sized compilers per slot from MemTotal only (30 GB / 3 slots / 3 GB = 3 compilers), ignoring that only ~7–8 GB was actually available (a 6 GB desktop installer process, ~22 agent sessions, 16 GB in swap). So both the first try and T46's single rebuild were killed in B974's merge (`context/notes/check.merge2.log` and `.killed`).

Also, `tools/gate.sh` ran clippy and the web build with cargo's default of one compiler per core (16), outside any test slot, beside other gates' test builds.

## Fix

- New `tools/slot.sh`, sourced by `check.sh` and `gate.sh`. It holds the slot lock code moved from `check.sh`, plus:
  - `wait_for_memory`: bounded wait (`HST_CHECK_MEM_WAIT`, default 300 s) until one compiler of `HST_CHECK_JOB_GB` fits over `HST_CHECK_MEM_FLOOR` (default: runner.toml's `min_free_mem_gb`, else 4 GB).
  - `admit_run`: takes an admission lock, waits for memory, fits the jobs, starts the build with `CARGO_BUILD_JOBS` set, and keeps the lock 30 s (`HST_CHECK_ADMIT_HOLD`) after the start, so slots that start together don't all count the same free memory.
  - `fit_jobs`: compilers = min(share, (MemAvailable − floor) / JOB_GB), at least 1.
- `check.sh` starts each try through `admit_run`; the one rebuild after a kill (T46) keeps halving the jobs.
- `gate.sh` takes a slot for clippy and webcheck and runs each through `admit_run` (memory checked again before the web build), niced.

## Verified

`tools/check.sh -p hst-base widescreen` passed (14 tests, 17 min on a loaded machine). `fit_jobs` chose 1 compiler with 8 GB free.

## Not verified / not 1:1

- The `gate.sh` clippy/webcheck path was not run end to end (a full workspace clippy takes long). Only `bash -n` and the slot functions were exercised.
- The kill-retry path was not provoked on purpose.
- A build can still be killed if outside processes grab memory mid-build after it started. The guard picks the biggest process, which this repo can't change. The one rebuild at half the jobs covers part of that.
- Gates get slower when the machine is loaded (one compiler at 8 GB free).
- The runner.toml `build` command (merge-fix sessions, nproc/4 jobs) is still outside the slots.
