# Merge health, 2026-12-12 (R24)

Report: iFizBox run, last day: 38 repairs and 6 evictions from the merge queue (7 landed, gate median 14 min, worst 70).

## Cause found in run.log / fixer.log

The failed gates were not bad merges. The gate worktrees `~/runs/opentennis/gates/gateN` had no link to the game disc,
so every test that needs it failed with `HST_REQUIRE_DISC: no …/gates/gateN/…iso` (19 of 20 failures on B1151's gate;
the 20th opens the disc too). The repair sessions committed nothing ("the gate's machine is missing the game disc"),
so each merge was evicted, parked as `wip/<ID>`, and restarted.

- `gate1` got its disc link at 13:48, `gate2` at 17:29; `gate3` still has none (checked 21:5x).
- Affected: B1150, B1151, B1152 (11:59-14:00), several repairs/evictions each.

## Chosen change

The one recommended change ("look into why merges fail the gate") is answered by the above; the fix is a guard, queued as
its own task: the gate refuses to start (and says so, no repair session, no eviction) when its folder has no disc link,
and links it itself from the main checkout's disc.

## Not verified / not 1:1

Only run.log/fixer.log and the link state were read; I did not count that every one of the 38 repairs had this cause
(older ones, e.g. T157a, T165, F145, had real merge fixes).

## R26 answer (2026-12-20)

Merge health on lumen (omarchy-desktop) found 1 thing off; the answer is **Raise gates_max to 3** on lumen. The task
for it is queued already (the check filed it), so nothing is filed again here. `gates_max` is a runner setting on that
machine, not repo code, so this task changes no product.

## Not verified / not 1:1

none
