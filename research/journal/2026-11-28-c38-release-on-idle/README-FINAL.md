# C38: queue a release when the run idles

## What was done

- `runner.toml` `[run]` now has `auto_release = { idle = true }`. The runner queues a release when the run idles with work landed (agent-runner docs/REFERENCE.md, auto release F63).

## How it was checked

- Loaded this worktree's `runner.toml` with the installed agent-runner 0.91.0 config loader. No warning mentions `auto_release`. The value parses as every=0, idle=true.
- The machine's `runner.local.toml` does not override it.
- The same load shows two older warnings, not from this change: `[run] backend is ignored` and `[run] model is gone, folded into [models] code`. Left alone. Filed as follow-up C39 (`agent-runner plan add C`, `--files runner.toml`).
- The earlier attempt on `wip/C38` held only T31a's changes (the two tasks had been combined into one session). T31a has since landed, so nothing was taken from it.

## Not verified / not 1:1

- The real run log at a run's start was not observed. This session cannot restart the run, so the loader that produces those warnings was called directly instead.
- An idle release actually being queued was not observed.
- No comparison against the original game applies.
