# B1151: adding a CPU by touch on phones

## Problem

On phones, on the local character select, tapping a second player's open card seemed to do nothing, so a CPU could not be added by touch.

## Reproduction

Test `a_tap_on_an_open_card_adds_a_cpu_picked_by_taps` in `crates/hst/src/play/main_menu/roster/touch_join_tests.rs`. It uses a phone-sized touch grid (874x402), taps only, and runs both with and without the person's own pick made first.

On main of 2026-12-12 it failed with "own_first false: a Confirm button".

The tap on the open card did add the CPU. But a tap on one of the CPU's faces never marked that face as shown, so the card had no Confirm button and the person could not finish the CPU's pick by touch.

## Cause

The CPU's pick runs through the COM cursor (`com_cursor.rs`, `with_com_cursor`). The tap's work is done on a temporary copy of the player, and the card is then restored from before the tap. The "face shown" flag set by the tap was dropped with that copy.

## Fix

The one-line fix (keep the shown flag when the card is restored, in `com_cursor.rs`) landed on main in B1156 (commit bc7d5cf6, 2026-12-13, journal `2026-12-13-b1156-touch-buttons`). B1151 adds no game code. Its two earlier attempts (`wip/B1151`, `wip/B1151-2`) did not merge: the merge gate's checkouts lacked the disc-image link then, so unrelated disc tests failed there.

B1151 lands only the tests:

- `a_tap_on_an_open_card_adds_a_cpu_picked_by_taps` (touch_join_tests.rs), the new test above.
- `a_com_picks_by_tap_on_a_phone` (`roster/lab_tests.rs`), extended: tap Kent on the CPU's grid, not ready yet, tap Confirm, then ready with Kent. Its old comment, which said a tap did not pick yet on a phone, is replaced.

Checked 2026-12-29 on main (d4a45396): `tools/check.sh -p hst main_menu` gave "TESTS PASSED: 966 tests". With B1156's line temporarily removed, both tests failed ("own_first false: a Confirm button" and "a Confirm button" in the lab test). The line was restored, so the tests do catch the bug.

## Not verified / not 1:1

- Not tried on a real phone or the iOS Simulator, nor by hand in the browser roster lab page. Only the lab's own code and the menu tests were run.
- The front-end is ours by design (PLAN.md), so there is no original behaviour to match against.
