# B869: app test of a lob at a human + CPU doubles team

## Question

B861a found the CPU partner giving way to a chasing human, and the one exception seen twice: a CPU nearer the net with a short run keeps the ball and hits first. Those were only in the original's recordings. B869 checks the app does the same, in a test that runs every time.

## What changed

Only `crates/hst-play/src/play/doubles_lob.rs`. Tests only, no game code.

- The scripted pad driver in the test gained two options:
  - `lazy`: stands still on every other ball coming at its team, leaving it to the partner.
  - `at_ball`: presses only once it is running at the ball. Before, standing still counted as near the ball. The defaults keep B861's test unchanged.
- `lob_back`: the computer team's swings (players 1 and 3) are turned into lobs, as B861a's `--lob` poke did in the original. Only the shot kind changes, not who chases. A first try with two scripted humans on team 1 pressing △ gave almost no lobs (their presses landed outside the swing window), so it was dropped.
- `human_team_lobs` runs a match of human player 0 beside computer player 2 and summarises each lob at that team:
  - ticks the CPU gave way to the human's valid shot record,
  - the longest stretch both were locked on,
  - each "keep" (the CPU staying on against a valid human record), with both runs and both z,
  - who hit next.
- New test `doubles_lob_human_team`: two matches, chars 1,6,3,2 on court 1 and chars 3,2,1,6 on court 3, 10000 ticks each (about 1–2 s).
  - Every nearer-the-net keep: both locked on at least 2 ticks, CPU hits next.
  - Every other keep: the human's run at least 2.0 m, so the CPU never keeps a ball from a human in reach outside the nearer-the-net case.
  - Every lob where both stay locked on 2 ticks or more has a recorded keep.
  - At least 20 lobs, at least one give-way, at least 2 nearer-the-net keeps, and at least one of those with the human in reach. That last one shows the nearer-the-net rule comes before the give-way rule.
- `explore_human_team_lobs` (ignored): prints the summaries. Env: `B869_TICKS`, `B869_CHARS`, `B869_COURT`, `B869_VERBOSE`.

## Results

- Test run: 40 lobs at the human team, 22 with the CPU giving way, 3 nearer-the-net keeps (1 with the human in reach). All asserts pass.
- Exploration, six 60000-tick matches (char orders 6,1,2,3 / 1,6,3,2 / 2,3,6,1 / 3,2,1,6 / 7,8,9,10 / 9,10,7,8 on courts 0–5):
  - 813 lobs at the human team, 399 with a give-way.
  - 8 nearer-the-net keeps. All had both locked on for 32–58 ticks, and the CPU hit first.
  - 36 keeps with the CPU's run under 2.5 m and the human's at 2 m or more.
  - 243 other keeps, human's run 2 m or more (the spec's later rules).
  - No keep against a human in reach outside the nearer-the-net case.

## Conclusion

The app matches the B861a finding: the CPU partner gives way to a chasing human (run under 2 m), and keeps the ball from one only when it is more than 1 m nearer the net with a run under 2.5 m; then both lock on and the CPU hits first. The test pins that, so a later change to the partner code that breaks it fails a normal test run. No app change.

## Not verified / not 1:1

- The other keeps beside a human (279 of 813 lobs in the exploration, human's run 2 m or more) were never singled out in the original's recordings. B861a's scan only reported the two nearer-the-net cases. They rest on the partner spec (`research/journal/2026-10-19-p11n2-partner/SPEC.md`, "Beside a human") and the partner port's fixtures.
- "Chasing human" is read as the human's shot record being in reach (run under 2 m), the spec's give-way threshold.
- The test reads runs and positions on the tick a keep shows, not inside the decision, with a plain sqrt rather than PS2 rounding. Fine for these margins, but a case right on 2.0 m, 2.5 m or 1 m could be classified wrong.
- Lobs are forced by setting the shot kind of the computer team's swings, as B861a did in the original. Rallies are not natural play.
- No lob-for-lob comparison with the original. B861a's captures are wall-clock vpad runs and cannot be replayed.
