# B1055 — fat LTO + codegen-units=1 release build: measurement (READY: needs the person)

Task: measure fat LTO with one codegen unit for the desktop release build (size, CPU ms/frame) against the
trimmed-features build from B1045, whose link was killed at about 8–9 GB.

## Outcome
- **Not measured.** The fat link is killed by agent-runner's own per-process memory cap, not by the machine running out
  of memory. Raising that cap is the person's call.

## Finding: what killed the link
- It is not the machine running out of memory. The kernel OOM count in `/proc/vmstat` stayed 0, no cgroup above the
  build had a memory limit or an `oom_kill` event, and 12–15 GB were available.
- Agent-runner's memory watch killed it. `[run] proc_max_gb` is `auto` (not set in `runner.toml`), which is a quarter
  of RAM: shown as 8 GB on this 30 GB machine. Every 10 s the watch SIGKILLs any process a runner slot started that is
  resident past that limit. `context/notes/run.log` has the lines, e.g. "2026-12-09T05:08:56 ended pid 217377, 8.5 GB
  resident, past [run] proc_max_gb (8 GB): rustc --crate-name hst", plus 05:11:29 (8.1 GB), 05:59:42 (7.8 GB) and
  06:41:29 (8.3 GB).
- So B1045's six kills were this same watch. B1045's guess that systemd-oomd did it is wrong.

## What was tried
All builds: `cargo build --release -p hst -j 8`, fresh target dir in the session scratchpad, no sccache, with
`CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1` in the environment, so `Cargo.toml` is unchanged.

1. Plain run in the agent shell: dependencies built, then the `hst` link got SIGKILL after 358 s in total.
2. Relink of `hst` in a systemd user scope under `background.slice` (not watched by systemd-oomd) with `MemoryMax=12G`
   and `MemorySwapMax=24G`: SIGKILL after 99 s. The scope's `memory.peak` was 10.28 GB and no swap was used, so the
   12 GB limit was not reached either. The fat-LTO rustc for `hst` needs more than about 10 GB; its real peak is unknown.
- Not tried on purpose: getting round the watch (another cwd or environment). It is the person's safety setting.

## Reproduction
The kill reproduces every time: the `run.log` lines above, and the SIGKILL in cargo's output. It is not a code bug,
so there is no fix in code.

## What unblocks
The person raises `proc_max_gb` in `runner.toml` `[run]` (e.g. to 16), or runs the build outside the runner. Then rerun:
- fat build as above;
- trimmed build (plain `cargo build --release -p hst`);
- compare raw and stripped size;
- `HST_SLOW=1 tools/bench.sh` on each, two interleaved rounds, median CPU ms/frame (B1045's method).

## Not verified / not 1:1
- Size and CPU ms/frame of the fat LTO + codegen-units=1 build: not measured, because the link is killed by the
  runner's 8 GB per-process cap.
- The real peak memory of the fat link: above 10.3 GB, not known exactly.
- Android/iOS fat-LTO builds: not tried.

## Open questions
- Raise `[run] proc_max_gb` (e.g. 16) so a slot can do this link, or drop the measurement?
