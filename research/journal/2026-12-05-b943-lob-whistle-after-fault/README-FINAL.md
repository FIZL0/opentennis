# B943: lob whistle after a fault

## Report

Lob sound keeps going after a lob is hit following a fault: it repeats and plays oddly.

## Cause

- After a fault is called, the receiver's swing that was locked on the faulted serve can still strike the ball
  during the call (B69 behaviour: the point stays over).
- A lob struck then starts the flight whistle. The whistle only stopped at the ball's bounce.
- The call lasts about 90 ticks, shorter than a lob's flight, so the next serve was set up with the whistle still on.
- During serve set-up (before the toss) the ball's flight is not stepped, so no bounce comes. The sound player kept
  re-pitching the whistle from the ball's height in the server's hand until the next hit: the "repeats and plays oddly".

## Fix

- `crates/hst-play/src/play.rs`: the whistle flag is turned off when the next point is set up (`next_point`) and
  when a change of ends begins.
- `crates/hst-base/src/audio.rs`: no change needed. The existing sound player stops a playing whistle as soon as the
  sim says it is off.

## Test

- `lob_after_a_fault_whistles_once` in `crates/hst-play/src/play/smash_marker.rs`. It plays a bot singles match to the
  bots' first fault, then the receiver strikes a lob during the call (as B69's test does). It asserts:
  - the lob starts one whistle, and no other whistle starts during the call;
  - the whistle is off from the second serve's set-up until that serve is hit.
- Before (main code + test): fails at tick 50, "the lob's whistle sounds on into the second serve (ball bounces 0)".
- After the fix: passes. hst-play: 571 tests passed.
- Before output: `context/b943/run1/before.txt` (git-ignored).
- Reproduced: yes, by the test above. Not reproduced by ear in the running game.

## Not verified / not 1:1

1. Not checked against the original game over PINE/PCSX2 whether the original also cuts the whistle at the next
   serve's set-up. In-match SFX only has to feel right (PLAN.md), so there is no oracle proof.
2. The fault-then-lob was driven by calling the strike directly in the test, not by live pad input. Bots never return
   faults, and scripted pad presses did not produce a return in 10 minutes of play.
3. Not listened to in the running game.
