# B847 — Aloha Beach: the plane after a won game flew too far

After a won game, court 2's plane (trigger type 6) flew past where the original's flight ends.

## Task

- Find why our reset came later than the original's.
- Match the original.

## Finding

- The original's natural flight is 249 steps.
- B261's longer flight (to z about −406) came from the forced conditions of its capture, not from a natural game.
- The reset already lands on the same tick in both games: the change of ends, or the next serve, after 280 point-over
  ticks.
- Ours took off one tick late. So the difference was the start of the flight, not the reset.

## Capture

Original, over PINE, tick by tick, with `scripts/b847_plane.py ticks`. Outputs are in `context/b847/`, not in git.

- A game-winning point on court 2.
- The plane turns on at the point-over phase's tick 31. That tick falls in a loading stall, as the scoreboard's pause
  ends.
- It takes its first step at tick 32 and is at z 335.77 at tick 33.
- It is at z −652.6932 at tick 280. Then the change of ends resets it.

## Cause

- Ours sent message 7 (the creatures hear the pause end) on the tick the players react (`PostPoint::reacted`).
- That tick is a tick after the scoreboard leaves its pause.
- So our plane took off a tick later than the original's.

## Change

- `crates/hst-play/src/play/npcs.rs`: new `pause_over` sends message 7 on the tick the scoreboard leaves its pause.
  - Post tick 31 in our game. That is the original's tick 32, so our post tick p maps to its tick p+1.
  - It does not fire at the match's end.
- Test `flyover_hears_the_pause_end_a_tick_before_the_reaction` checks three things: heard at tick 31, reacted at tick
  32, and no message at the match's end.

## Check

- In our harness, the plane turns on at post tick 31, flies 249 steps, and resets at the change of ends.
- `scripts/b847_plane.py` is from B836's `b836_plane.py`. Its modes:
  - `setup`: court 2 singles. Saves scratch slot 9.
  - `watch [zero] [POINTS]`.
  - `ticks [POINTS]`.

## Not verified / not 1:1

- Only one natural flight was captured. It was a game won before a change of ends.
- The reset by the next serve was checked only in our game, not in the original.
- The plane's z step varies a little per flight in both games, about 3.987 to 4.002. So the end z differs slightly from
  flight to flight. The step count matches.
- Court 9's trigger type 40 also hears message 7. It now hears it a tick sooner too. That was not checked against the
  original.
