# B1165: daily_doubles_tier_two test depends on the date

Task B1165: the test `daily_challenge::tests_pick::daily_doubles_tier_two_plays_both_picks` failed on main, so every merge gate failed with it.

Before the fix, on main's code on 2026-12-14, `tools/check.sh -p hst daily_doubles_tier_two` ended in TESTS FAILED. The panic was at `crates/hst/src/play/main_menu/daily_challenge/tests_pick.rs:257`, with `left: (1, Some(5), 3, true, 1)` against `right: (1, Some(5), 2, true, 1)`.

The cause is the test's date. It expects the human partner to keep character 5 in costume 2. On 2026-12-14 the Stock Doubles daily's tier 1 computer player is character 5 in costume 2 (on 2026-12-01 it was (1,3) and (4,8) instead). When the run launches, a human sitting on a computer player's look moves to the next costume, so the run keeps costume 3. The game does this correctly. B1156 (card_carry.rs and com_cursor.rs) is not the cause.

Pinning the date in the test did not work. The Daily page re-reads the real clock when ✕ opens the pick, through `net::daily::today()` and the bug-record session clock, which is set once per process. A pinned day in the test's `page()` gets replaced.

The fix is in the test only. A new helper, `partner_costume_clear_of_foes(day, ch)`, takes the first costume from 2 upward that no computer player of the day's first two Doubles tiers wears. The test picks that costume and expects it back. Today that is costume 3.

After the fix, `tools/check.sh -p hst daily_` ends in TESTS PASSED with 48 tests.

## Not verified / not 1:1

none (test-only change; no gameplay or original-game behaviour involved)
