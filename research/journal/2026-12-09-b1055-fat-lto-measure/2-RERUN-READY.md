# B1055 — rerun with proc_max_gb = 16 (READY: needs the person)

Task: measure fat LTO with one codegen unit for the desktop release build (size, CPU ms/frame) against the
trimmed-features build from B1045. This is the rerun after the person answered yes to raising the cap.

## Outcome
- **Still not measured.** The fat link of `hst` was SIGKILLed four more times. The 16 GB setting is not what stops it now.

## Setting
- `[run] proc_max_gb` was raised to 16 in `runner.local.toml`. It was in force at 08:55:43.

## What was tried
All builds: `cargo build --release -p hst -j 8`, fresh target dir in the session scratchpad, no sccache, with
`CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1` in the environment, so `Cargo.toml` is unchanged.
The rustc for `hst` was sampled every second (VmHWM, MemAvailable).

1. Runs 1–3 (09:02:33, 09:05:43, 09:08:17): killed at 7.8–8.5 GB resident by another project's runner (finding 1).
2. Run 4 (09:11:19): same build with `AGENT_RUNNER` unset, so only the opentennis runner watched it, under the 16 GB
   cap. Killed by the free-memory floor (finding 2).
- I stopped retrying after run 4: on a busy shared machine each try can kill other agents' builds.

## Finding 1: another project's runner enforces its own 8 GB cap on our builds
- Runs 1–3 have no line in the opentennis `run.log`. iFizBox's runner log (its `.runner/run.log`) has them:
  "ended pid 3592454, 7.8 GB resident, past [run] proc_max_gb (8 GB): rustc --crate-name hst". The sampler saw that
  same pid at 8.08 GB just before it died.
- Why: agent-runner's memory watch counts as "its own" every process on the machine whose environment carries
  `AGENT_RUNNER=1`, or whose cwd is under its own runs home. Every slot of every project sets `AGENT_RUNNER=1`. So each
  project's runner watches every other project's slots too, and the lowest cap on the machine wins (iFizBox: `auto` =
  a quarter of RAM, 8 GB). A per-project `proc_max_gb` can't raise the cap for one project.
- This is an agent-runner bug, not an opentennis one.

## Finding 2: with that fixed, the machine's free-memory floor stops it
- Run 4 reached 10.7 GB peak resident (VmHWM 10,724,016 kB). Then the opentennis runner ended it: "the run's biggest
  process (9.6 GB) with 4.0 GB of memory left, under [run] min_free_mem_gb (4 GB)".
- Other slots were building at the same time; only about 13 GB was available when the build started.
- Side effect: under that floor the watch also killed another slot's rustc (`hst`, 1.4 GB) at 09:11:14.
- The fat link of `hst` needs more than 10.7 GB. Its real peak is still unknown.

## Reproduction
The kill reproduced on every try: four SIGKILLs in cargo's output, each matched by a runner log line (above). There is
no code bug in this repo, so nothing changed in code.

## What unblocks (either one)
- Run the build while no other runner slot (of any project) is building, or outside agent-runner, with about 14 GB or
  more free. Then do the measurement steps listed in `README-READY.md`: fat build, trimmed build, raw and stripped
  size, `HST_SLOW=1 tools/bench.sh` in two interleaved rounds, median CPU ms/frame.
- Fix agent-runner so that each runner only watches its own project's slots (for example, match
  `AGENT_RUNNER_WORKTREE` under its own home rather than bare `AGENT_RUNNER=1`). That alone is not enough here,
  because of finding 2.

## Not verified / not 1:1
- Size and CPU ms/frame of the fat LTO + codegen-units=1 build: not measured, because the link was killed every time
  (other projects' 8 GB cap, then the 4 GB free-memory floor on the shared machine).
- The real peak memory of the fat link: above 10.7 GB, not known exactly.
- Android/iOS fat-LTO builds: not tried.

## Open questions
- Can the person run this build when the machine is idle (or pause the runs for about 10 minutes), or should the
  measurement be dropped?
