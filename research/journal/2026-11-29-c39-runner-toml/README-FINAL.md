# C39: drop the two old `[run]` settings from runner.toml

## What was done

- `runner.toml`: deleted `[run] backend = "claude"` and the three-line comment above it about Pi (agent-runner ignores `backend` now).
- `runner.toml`: moved `[run] model = "opus"` to a new `[models]` table at the end of the file as `code = "opus"`. The value is unchanged.

## How it was checked

- Loaded this worktree's `runner.toml` with agent-runner 0.91.0's `Config` class (`agent_runner.config`, called from the worktree root). `warnings` is an empty list, and `models["code"]` is `"opus"`.

## Not verified / not 1:1

- none
