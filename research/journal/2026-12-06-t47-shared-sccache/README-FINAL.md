# T47 — keep the shared sccache server alive across sessions

## Problem

One sccache server serves every checkout's builds. The first cargo to compile starts it, and it keeps the environment of that first process. When an agent session started it (env `AGENT_RUNNER=1` and `CLAUDE_CODE_SESSION_ID`), agent-runner's `end_orphans` killed it when that session ended (08:58:57, 2026-12-06). Other builds' cacheable compiles then failed with "server shut down unexpectedly".

The server running at the time of this task also had `TMPDIR=/home/ryha/runs/opentennis/merge/target/test-tmp`, inherited from check.sh's T28 `TMPDIR` export. Its temp files therefore depended on one worktree's `target/`.

## Change

`tools/check.sh`, functions `sccache_tainted` and `shared_sccache`, run after `moved_checkout` and before `TMPDIR` is exported:

- When `RUSTC_WRAPPER` is sccache, check.sh starts the server itself, detached (`setsid`, cwd `/`, lock fd 9 closed). It runs with `AGENT_RUNNER`, `CLAUDE_CODE_SESSION_ID`, `TMPDIR` and `SCCACHE_STARTUP_NOTIFY` removed, and with `SCCACHE_IDLE_TIMEOUT=0`, so it never exits on idle.
- If a server already runs and carries none of those variables, it is left alone.
- If it carries them, it is stopped and replaced only when no sccache client (a compile) is running at that moment. Otherwise it is left for a later check.sh.

## Verified

- Started a server with the same command on a spare port (`SCCACHE_SERVER_PORT=4299`, scratch `SCCACHE_DIR`). Its environment had `SCCACHE_IDLE_TIMEOUT=0` and no `AGENT_RUNNER`, `CLAUDE_CODE_SESSION_ID` or `TMPDIR`. Its cwd was `/` and it had its own session id. Then stopped it.
- Ran `shared_sccache` against the live machine. It detected the live server as tainted (`TMPDIR`). With compiles from another slot running, it left the server alone.

## Not verified / not 1:1

1. The swap of a tainted server was not exercised end to end on the live server. Other slots were compiling through it the whole time, and stopping it would have broken their builds.
2. Small race: a compile that starts between the "no client running" check and `--stop-server` would see the server go away once.
3. Any cargo run outside check.sh (release builds, shot builds) that finds no server still auto-starts one with its own environment. check.sh replaces it at its next idle moment.

Rendering and gameplay parity do not apply (build tooling only).
