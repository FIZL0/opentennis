# T34: tour setup test that failed only under load

Task: make `play::main_menu::tests::tour_setup::right_crosses_to_the_panel_and_left_back` robust.
It failed in F64's merge gate under load ("line 15 at 17 from the hand, line 16 nearer", tour_setup.rs:399)
and passed when run alone.

## Cause

Not wall-clock time: a shared, process-wide pointer state.

- `home::scrolled` (B840) keeps a scrolling list where it last stood while the mouse rests over it. It asks
  `pointer::over`, which reads the static `AT` (where the mouse last was).
- The tests that run the `pointer` system (resting_mouse_keeps_the_pads_cursor, the_mouse_drags_a_player_card,
  touches_and_clicks_reach_pending) write `AT` and leave it set when they finish. `MOUSE_IDLE` defaults to false.
- When one of them ran before or alongside, the Tournament setup's long people list (sample "tour-big") was held
  at a stale shift from the shared `SHIFTS` table instead of centring on the cursor's line. The hand landed off
  the expected line.

## Proof

Forcing `pointer::over` to return true in test builds (a mouse resting on the list) makes the test fail alone,
with the same message as the merge gate.

## Fix

`crates/hst/src/play/main_menu/pointer.rs`: `over` returns false under `cfg!(test)`. In unit tests the mouse is
never over anything drawn. No test depends on `over` being true (checked: none exercises the resting-mouse hold
or the transfers tooltip). No timeout was widened.

## Verified

`tools/check.sh -p hst main_menu`: 575 tests passed.

## Not verified / not 1:1

None: a test-harness fix; no gameplay or visuals changed.

Limit: the resting-mouse hold of lists (B840) and the mod transfers tooltip can no longer be unit-tested through
`over`. A future test of them needs a per-test pointer instead of the static.
