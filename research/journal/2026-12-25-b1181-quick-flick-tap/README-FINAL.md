# B1181 — quick flicks on menu lists pressed the row instead of scrolling

## Report

T171's by-hand checks (journal `2026-12-25-t171-by-hand-checks`), on the Android emulator and the iPhone:

- A 50 ms flick on Settings > Graphics opened Frame Limit's dropdown.
- A 100 ms flick toggled Original Mode.
- A 10 ms flick (inside one frame) on the iPhone toggled Character Shading.

Slower drags and 60–80 ms flicks worked.

## Why the earlier check missed it

The task line said "still broken after F33", but F33 (1P removes a player with □) never touched finger scrolling. Its check was a main_menu test of □ remove plus a `--shot` of the hover hint, nothing about touch.

The drag code is B1078/B1091. Their tests in `crates/hst/src/play/main_menu/pointer/drag_tests.rs` always fed a Started event, then one Moved event per frame, then Ended. Every drag was therefore seen moving while the finger was down. None had the press and the lift in one frame, or a lift with no move frame before it, which is what a fast flick on a phone gives.

## Cause

The pointer system only turned a press into a drag while the finger was still down and a frame saw it past `SLOP_DRAG` (8 px in 448-high units). On lift it never compared the lift point with the start, so it tapped the start row.

Second part, found while fixing: Bevy's `Touches` keeps the last *pressed* position for a released touch, not the Ended event's position. The lift point therefore has to be read from the raw TouchInput Ended message.

## Fix

`crates/hst/src/play/main_menu/pointer/system.rs`:

- The system reads this frame's TouchInput Ended events.
- On lift, if the finger never counted as dragged and the lift is `SLOP_DRAG` or more from the start, it counts as dragged (no tap).
- Unless the finger is on a carryable player card, a drag is made there and then, on the same target as a normal drag (list or select column), moved to the lift point, and released. A fast flick therefore keeps going.
- The finger's down time is recorded as one frame before the frame that saw it go down (it touched some time in between). A one-frame flick therefore has a speed and can fling.

## Check, before and after

Two new tests in `crates/hst/src/play/main_menu/pointer/drag_tests.rs`:

- `a_flick_inside_one_frame_scrolls_and_presses_nothing`: Started at row 5 and Ended 60 px up, in the same frame.
- `a_flick_seen_only_at_the_lift_scrolls_and_presses_nothing`: down one frame, lifted 60 px up the next.

On main's code (before the fix) both failed: `tools/check.sh -p hst drag_tests` → TESTS FAILED. Each panicked with the pointer sending `[(Row(5, Press { ... ok: true ... }), true)]`, i.e. it pressed row 5 and did not scroll. Output in `context/b1181/run1/before.txt`.

After the fix:

- `tools/check.sh -p hst drag_tests` → TESTS PASSED: 10 tests.
- `tools/check.sh -p hst main_menu` → TESTS PASSED: 955 tests.

## Not verified / not 1:1

- Not rechecked by hand on the iPhone or the Android emulator. The tests drive the same pointer system with the same touch event patterns the devices give (press and lift in one frame, or no move between). A by-hand flick on Settings > Graphics on a phone would confirm it.
- A quick flick that starts on a carryable player card (Ready to play? / character select) is now not a tap, but it neither scrolls nor carries (the old carry needs a move frame). Menus don't have to match the original, so nothing 1:1 is involved.
