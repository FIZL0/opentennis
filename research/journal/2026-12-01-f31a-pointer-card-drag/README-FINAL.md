# F31a — Mouse and touch drag player cards on Ready to play?

## What landed

- On the local Ready to play? screen, the mouse and touch now drag player cards between slots, as the controllers screen already does with the mouse (B597).
  - The drag shares that screen's `Drag` state and `Act::Carry` / `Act::Land`, its `lift_by` look and `gold_ring`.
  - Dropping a card on another slot swaps the two players through F31's `swap_players`, so controllers, computer-player flags and picks move with them. Off every slot, the card goes back to its own slot.
  - Focus follows the slot under the pointer, so F31's gold ring shows where the card would land.
  - A still press is the plain tap (✕ is F31's pick-up).
- Sounds: lift Sound 2, swap Sound 0, put back Sound 1. The same as the controllers-screen drag and F31's pad drop (which plays Sound 1 on a swap).

## Code

- `crates/hst/src/play/main_menu/assign_drag.rs`:
  - `Menu::lifts(row)`: which seat a pointer press would lift. That is the controllers screen's draggable seats, or a Ready-to-play card F31's carry could pick up (`card_carriable`). None while a pad or keys carry holds one.
  - `player_target`: the drop slot, from `confirm_geo().plates`, filtered by F31's `card_swaps` rule.
  - `carry_player` / `land_player`: set `carry` and `drag`. Landing swaps the players, or puts the card back in its slot.
  - `held_by_pointer`: `card_carry::lift` uses it, so a card held by the pointer follows it instead of F31's 75%-toward-target offset.
- `pointer/system.rs`:
  - The mouse press uses `lifts` (it used `draggable`). A release without a move counts as a click on Assign and Confirm.
  - Touch: a finger down on a liftable card on the Confirm screen, moved past `DRAG_CARD` (6 px of 448), sends Carry. Lifting it ends with Land. A canceled touch lands at its start, which puts the card back.

## Checked

- `pointer::tests::dragging_a_player_card_swaps_two_slots`: the real pointer system with touch events in 16:9, 16:10, 4:3, 21:9, 9:16 and 4:1 windows.
  - 3P (a pad human) is dragged onto 2P's slot (a computer player). They swap, and the pad follows.
  - Dropped off every slot, the card goes back.
  - A still press is the tap.
- `pointer::tests::the_mouse_drags_a_player_card`: the mouse through the real `pointer` system (button held, a 1 px move still a press, past `DRAG_CARD` the card lifts, release on 2P's slot swaps), at 16:9, 4:3, 21:9 and 9:16; it and B233's resting-mouse test share a lock because `MOUSE_IDLE` is a global.
- 523 main_menu tests pass.

## Not verified / not 1:1

- The front-end is ours to design (PLAN.md: menus don't have to match the original). The original has no equivalent to check against.
- Touch drag on the controllers screen was not added. This task is scoped to Ready to play?.
- No live screenshot of a pointer drag was taken. The look is F31's held card, verified by its tests.
