# T145: singles stats test fails beside other tests

`play::match_stats::tests::singles` failed only when run alongside other tests. The failing assertion was the
12:34 match-time digits.

## Cause

The stats screen layout converts the match's frame count to h:m:s using the process-wide match rate,
`hst_base::match_speed::current()`.

The European-disc 50 Hz bot-match tests in `crates/hst-play/src/play/fifty_hz.rs` call
`match_speed::test_sim_hz(50)` and keep that rate for their whole run, holding the `EU_DISC` mutex. They reset it to
60 before releasing the mutex.

A singles test running at the same time saw 50 ticks/s. So 45240 frames read as 15:04.8 instead of 12:34.

## Fix

The singles test takes the same `EU_DISC` turn lock (poison-tolerant) and asserts the rate is 60 before it lays out
the screen. No game code changed.

## Verified

`tools/check.sh -p hst-play match_stats` passes (34 tests).

## Not verified / not 1:1

- The parallel failure was not reproduced on demand. It needs the European disc fixture and the 50 Hz test to overlap.
  The fix rests on reading the shared state.
- Test-only change. There is nothing to compare with the original game.
