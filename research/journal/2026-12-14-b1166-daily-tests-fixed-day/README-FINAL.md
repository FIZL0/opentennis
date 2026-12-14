# B1166: Daily Challenge tests run on a fixed day.

## Why B1165's check missed it

- The "still broken" report came from context/notes/merge-gate.log, last written 2026-12-14 06:05, before B1165 landed at 12:17. That log shows the original failure (tests_pick.rs:257, left (1, Some(5), 3, true, 1) vs right (1, Some(5), 2, true, 1)), not a new one. On main after B1165, `tools/check.sh -p hst daily_doubles_tier_two` passes today.
- B1165's check was one run on one day (2026-12-14). It fixed one test against one kind of collision, but the tests still read the real clock, so any other day could break them.

## Before (main's code, clock faked)

- fake_clock.c in this dir is an LD_PRELOAD shim that shifts CLOCK_REALTIME by FAKE_OFF seconds. I ran main's hst test binary filtered to `daily_challenge` with the clock moved to every day from 2026-11-14 to 2028-01-18.
- On main it FAILED on 2027-11-11 and 2028-01-02: `daily_challenge::tests_pick::daily_tier_two_plays_tier_one_pick` panicked at tests_pick.rs:215, left (3, 2, true) right (3, 1, true). Same cause as B1165 in the Singles test: tier 1's computer player wears character 3 in costume 1, so the launch moves the human pick to costume 2.
- `daily_doubles_tier_two_plays_both_picks` passed on every one of those days.

## Fix

- `daily_challenge/page.rs`: new `daily_day()`, the day the Daily page opens on. Outside tests it is `board::today()` (US Eastern date, unchanged). In tests it is a fixed Test day, `TEST_DAY = "20261214"` (the day B1165 broke), or `HST_DAILY_TEST_DAY=YYYYMMDD` to try another.
- `page.rs` daily_today, `sample.rs`, and the test helpers in tests_pick, tests_cursor, tests_scroll, tests_board now use `daily_day()` instead of `board::today()`. No other daily_challenge test read the clock (the rest use fixed literal days like "20261201").
- tests_pick.rs: new `costume_clear_of_foes(day, ch)` for the Singles test, like B1165's Doubles helper: first costume from 1 up that tier 1 and 2's computer players don't wear for that character.
- The task brief named crates/hst/src/play/main_menu/board.rs; no such file was needed (`board` is the `net::daily` alias), the seam lives in page.rs.

## After

- `tools/check.sh -p hst daily_challenge`: TESTS PASSED, 40 tests.
- With the clock shim on 2027-11-11 and 2028-01-02: 40 passed, 0 failed (tests no longer read the clock).
- `HST_DAILY_TEST_DAY` set to every day from 20261015 to 20290221 (861 days, incl. 20261214, 20271111, 20280102): 0 failures.

## Not verified / not 1:1

None (test-only seam; no gameplay or original-game behaviour involved; the shipped page still reads the real date).
