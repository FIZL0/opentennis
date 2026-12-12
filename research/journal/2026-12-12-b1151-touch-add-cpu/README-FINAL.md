# B1151: adding a CPU by touch on phones

## Problem

On phones, on the local character select, tapping a second player's open card seemed to do nothing, so a CPU could not be added by touch.

## Reproduction

New test `a_tap_on_an_open_card_adds_a_cpu_picked_by_taps` in `crates/hst/src/play/main_menu/roster/touch_join_tests.rs`. It uses a phone-sized touch grid (874x402), taps only, with 1P on the keyboard seat, and runs both with and without 1P's own pick first.

On main it fails with "own_first false: a Confirm button".

The tap on the open card did add the CPU and open its pick for the person. But a tap on one of the CPU's faces never marked that face as shown on the CPU's card. The card stayed on "tap a player" with no Confirm button, so the person had no way to finish the CPU's pick by touch.

## Cause

The CPU's pick runs through the COM cursor (`com_cursor.rs`, `with_com_cursor`). The tap's work is done on a temporary copy of the player, and the card is then restored from before the tap. The "face shown" flag set by the tap was dropped with that copy.

## Fix

`com_cursor.rs` keeps the shown flag on the card when it restores it (one line).

After the fix:

- `a_tap_on_an_open_card_adds_a_cpu_picked_by_taps` passes.
- The roster lab test `a_com_picks_by_tap_on_a_phone` (`roster/lab_tests.rs`) now also taps Kent on the CPU's grid, taps Confirm, and checks Kent is picked. Its old comment said a tap there didn't pick yet on a phone; that comment is out of date.
- All 933 main_menu tests pass.

## Not verified

- Not tried on a real phone, and not tried by hand in the browser roster lab page. Only the lab's own code and the menu tests were run; no device was available.
- The front-end is ours by design (PLAN.md), so there is no original behaviour to match against.
