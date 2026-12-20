# T170 phantom flaky test

T170's "test" `because no test failed and main isn't broken.` is not a test. No such name is in crates/ or tools/. Nothing raced, nothing was flaky, and no test failed in B1175's gate. So nothing in this repo was changed, and no timeout was widened.

## How it came about

Times are from the run log, 2026-12-19 and 2026-12-20.

- 23:54:53: B1175's merge gate queued.
- 23:55:03: the run paused.
- 08:50:23: pause was taken back.
- 08:50:25: the gate was marked failed with only "(gate timed out)".
- 09:03:18: the first repair session found nothing wrong.
- 09:03:42: the second repair session ran all of tools/gate.sh on the merge. It exited 0 in 3 min 16 s, and it wrote this line:
  ``- **`FLAKE:` / `MAIN:`:** I'm giving neither, because no test failed and main isn't broken.``
- 09:10:21: the runner took that line for a FLAKE line and filed T169 and T170, one for each half of the sentence. T169 is `/ MAIN::** I'm giving neither`.
- 09:10:20: B1175 landed.

Feeding that line to the installed runner's (0.130.0) own regex and `flake_names` returns exactly the T169 and T170 names.

The timeout cause was confirmed by reading the code: gate_pool's wall-clock `communicate(timeout=...)` against pause's SIGSTOP. It was not reproduced by running it.

## Fixes

Both belong in agent-runner, filed there as B1181 (marker lines; our duplicate F819 was dropped into it) and F820 (paused time counts toward the gate timeout). Until they ship, it can happen again: a filed "make the test X robust" whose X reads like prose is this bug.

## Not verified / not 1:1

No game behaviour was touched. The pause timeout was read from code and log times, not reproduced.
