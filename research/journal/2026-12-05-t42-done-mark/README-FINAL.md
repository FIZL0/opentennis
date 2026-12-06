# T42: tools/done.sh leaves the runner's done mark

## Problem

On 2026-12-05 all 4 runner slots sat idle for 30 to 100 minutes after their tasks had finished. The runner's stop waiter only ends a finished session when the slot's `slotN.finished` file exists, and `tools/done.sh` did not create it. Sessions stayed open for up to 3 h. T38 finished at 21:16 and was ended by hand at 22:57.

## Change

- `tools/done.sh` has a new shell function, `finished_mark`.
- It runs only when `AGENT_RUNNER_SLOT` is set.
- It asks agent-runner's own Python (the interpreter from the `agent-runner` script's shebang) for `finished_mark()` and touches the path it returns. The path therefore follows agent-runner's settings (notes dir under the main checkout) and is not hard-coded.
- If that fails, it prints a warning telling the session to run `agent-runner finish "<summary>"`. The wrap-up does not fail.
- It is called after the commit succeeds, in all three modes: tick, `--blocked`, and `--spec`. Each of these ends the session, as agent-runner's own `done` does (it also touches the mark for `--blocked`).
- Nothing is marked when tests or the commit fail, or when run outside a slot (main checkout, by hand).

## Checks

- Ran the function with `AGENT_RUNNER_SLOT=t42test`. It created `context/notes/slott42test.finished` in the main checkout; the file was removed afterwards.
- With the variable empty it does nothing and returns 0.
- The real slot's mark is checked by this task's own `done.sh` run.

## Not verified / not 1:1

none. This is not a port. The real stop waiter ending a session on the mark was not watched end to end in this session, because the mark ends the session itself.
