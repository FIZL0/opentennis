# T169: no test "/ MAIN::** I'm giving neither"

T169 asked to make `/ MAIN::** I'm giving neither` robust.

## Found
- No such test exists, and no test failed.
- The name came from a repair session's last lines in agent-runner's
  fixer.log (merge B1175): a bullet saying it was giving neither
  FLAKE nor MAIN.
- agent-runner's flake parser matches `FLAKE:` on any of the last 5
  lines, so it filed the bullet's words as two flaky tests. T169 and
  T170 were filed as false flakes this way.

## Changed
Nothing in this repo: no test and no game code. There is no test to
make robust; the cause is in agent-runner.

## Upstream (agent-runner's own plan)
- B1181: the flake parser reads prose as flaky tests (new).
- F820: a gate's timeout counts paused time (already filed).
T170 is the other half of the same sentence.

## Not verified / not 1:1
- The pause-timeout cause (F820) is inferred from the code and times,
  not reproduced.
- The parser bug is filed (B1181), not fixed here.
