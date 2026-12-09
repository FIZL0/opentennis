# T129: `hst-play lib test build` is a compile, not a test; it was killed for memory and the retry never fired

"hst-play lib test build" is not a test. It is the compile of hst-play's lib test target. In V9's merge gate (2026-12-06
22:34) the runner's memory guard (`[run] min_free_mem_gb = 4`) killed that 2.6 GB rustc while slot builds and V9's
release builds were running. The gate reported BUILD FAILED; the rerun passed alone.

## Findings

- T46 had added to `tools/check.sh` a rebuild once for a compiler killed by a signal before any test ran. It never
  fired. It matched only cargo's `(signal: 9 …)` text.
- With `RUSTC_WRAPPER=sccache` the compiler is a child of the sccache server. Reproduced with a scratch crate and
  `kill -9` on its rustc: the sccache client prints `sccache: Compile terminated by signal 9`, and cargo reports
  `(exit status: 2)`. So the kill was not recognised, nothing was rebuilt, and the summary did not even say memory was
  the cause.
- Second race: `context/` in every worktree is a link to the main checkout's `context/`, so every checkout's
  `check.sh` wrote the same `context/notes/check.log`. A run's kill check and its failure summary could read another
  checkout's log mid-write. The fixing session could not read V9's error because another run had overwritten it.

## Fix (`tools/check.sh`)

- `killed()` also reads sccache's `Compile terminated by signal N` line and takes the crate from the following
  `could not compile \`X\` (kind)` line. Tested on the reproduced log (prints `rustc for t129killme (lib) ended by
  signal 9`) and on cargo's direct form.
- Before the rebuild it waits up to `HST_CHECK_MEM_WAIT` seconds (default 300) for MemAvailable ≥ 2×`HST_CHECK_JOB_GB`
  + 4 GB, then rebuilds with half the build jobs.
- Log per checkout: `check.log` in the main checkout, `check.<dir>.log` in worktrees. The `.killed` copy follows the
  same name.
- No timeout was widened.

## Not verified / not 1:1

Driven end to end once: `tools/check.sh -p hst-sim` with `SCCACHE_RECACHE=1`, `kill -9` on that build's hst_sim
rustc; it printed `rustc for hst-sim (lib) ended by signal 9 … building once more` and then passed. The memory wait was
not exercised (memory was free). A second kill during the rebuild still fails the run; that is
real memory exhaustion, and the guard's call. Nothing here touches gameplay, so there is nothing to match against the
original.
