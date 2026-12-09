# F126: Resuming a saved match asks who plays which side

## Before

Picking a local save on the Continue screen started its match at once. `launch_flags` and `remap`
(`crates/hst/src/play/main_menu/continue_screen.rs`) put the save's human seats on today's devices in order, with no say
from the player.

## Now

- Resume on a local save opens the controllers screen (`Screen::Assign`) with the save's mode (singles or doubles).
- Its human seats are prefilled with today's guess, using the same `remap` rule: menu seats kept, then keyboard, then
  gamepads in sorted order, including pads not on a menu seat.
- Its computer seats are marked computer and fixed. They can't be swapped, dragged, removed or given a controller
  (`resume_seats_fixed()` guards in `menu_impl.rs`: `swap_at`, `can_bot`, `droppable`, `pickable`; and `drag_swaps` in
  `assign_drag.rs`).
- Each seat's card shows the save's character and costume as a ready pick.
- The guess needs the gamepad list, which the Continue press doesn't have. `resume_prefill` runs once a frame from
  `step_sys.rs`, after the presses, and applies the guess on the frame the step opens.
- Start launches the match. The match plays the seats exactly as left (`picked`): a human seat left open plays as the
  computer, and no device is moved in.
- Back restores the menu's mode, seats, computer players, picks and chosen card, and returns to the Continue list with
  no save pending.
- Online saves are unchanged: they still go to their lobby.

## Spec review findings

1. The prefill didn't use `remap` and missed pads not on a seat. Now it uses `remap` with the real pad list.
2. An open seat at Start was silently auto-filled. Now it plays as the computer.
3. The diff touches `menu_impl.rs`, `assign_drag.rs` and `step_sys.rs`, which are not on the task's files line. They are
   needed for the fixed computer seats and the pad list. Kept as small local edits.
- Showing the save's picks on the cards was kept. Without it the cards said "Not picked yet".

## Tests

- `continue_screen.rs` `resuming_asks_who_plays_which_side`: a 2-human doubles save opens Assign with seats
  `[keys, COM, pad, COM]` and the picks with outfits. `launch_flags` gives `k,-,0,-`. Swapping the humans gives
  `0,-,k,-`. Back returns to Continue as it was. Start gives Playing and Launch.
- `resume_seats_guess`.
- `tools/check.sh -p hst continue`: 28 passed. `tools/check.sh -p hst main_menu`: 814 passed.

## Not verified / not 1:1

- No screenshot of the step was taken. Menus are ours, not 1:1 (PLAN.md); the test covers the behaviour.
- Not run on a live build with real gamepads.
- The first frame after Resume may draw the seats before the pad guess lands (one frame).
