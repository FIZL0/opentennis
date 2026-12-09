# T144: play::snapshot::tests::tiebreak_points_sound test memory (no change)

## Question

The runner filed T144: the test `play::snapshot::tests::tiebreak_points_sound` held 1 GB in merge2 until the run's memory watch ended it. Does it grow, and does it need a code change?

## What the test does

It builds one singles match app (court 1, one game, first set human but autoplaying) with a test sound mixer (court and gallery banks). It then:

- Runs idle pads tick by tick, at most 60 * 60 * 25 = 90 000 ticks.
- Flips the first game to the other side so the match reaches a tiebreak at 1-1.
- Checks that each tiebreak point starts sounds and that each tiebreak score shows a chime.
- Stops at match over.

Every loop is capped. The only per-tick state is one score string.

## Suspect checked

The test mixer has no audio output, so its playing and voice lists are never drained by rendering. The question was whether they grow.

## Measurements

Debug test binary, run alone with `--test-threads 1`, ISO present, RSS sampled every 0.25 to 2 s:

- Normal run: passes in 4 to 10 s. Peak RSS (VmHWM) 158 to 161 MB over 4 runs. RSS goes 109 to 141 to 157 MB in the first second, then stays flat to exit.
- Worst case, probe (temporary, reverted): the match forced to run the full 90 000 ticks by resetting the tiebreak points to 0-0 at 5. That gave 85 tiebreak points, 72 chimes and 3 161 sounds started, in 17 to 24 s. RSS stayed flat at 159 to 161 MB the whole way.
- Ran past match over for all 90 000 ticks: flat at 159 MB.

## Conclusion (no change)

Nothing in the test grows, so no code change is made. Its own peak (about 160 MB) is well under the 470 MB heavy-test turn its setup takes.

The 1 GB was the whole test binary under machine-wide memory pressure. agent-runner's memory watch blamed the running test, as found in T139 and T140 the same day (see `research/journal/2026-12-07-t140-rerun-sounds-test-memory/README-FINAL.md`).

## Not verified / not 1:1

None. No gameplay, rendering or sound behaviour was touched, and nothing was compared against the original.
