# F31 — 1P moves players between slots on the local Ready to play? screen

## What landed

- On the local Ready to play? screen (everyone has picked), 1P's controller or keyboard can carry a player card to another slot.
  - ✕ on a player card picks it up (Sound 2).
  - The arrows carry it over the other slots. Only the slots move the carried card, as they lie on screen, using the online pill-step nearest-rect rule.
  - ✕ drops it on another slot, and the two players trade slots: controller, computer-player flag, pick (character, costume, ready, handicap) and grid scroll all move with them.
  - If 1P's slot gets a new device, that device becomes p1 and drives the menus.
  - ○ puts the card back, and focus returns to its slot.
  - ✕ on its own slot puts it down and runs the old ✕-on-a-plate (that card is picked again).
  - A drop that would leave 1P's slot without a controller is refused (Sound 1, the card stays held). This is the same rule as the controllers screen. It now lives in a shared `Menu::empties_1p`, which `drag_swaps` uses too.
- Not offered in a cup (Tournament pick), in a Challenge/Gauntlet pick, or online.
- Another device that taps the strip is ignored while 1P carries.

## Look

- Shared with the controllers screen's mouse drag: `assign_drag::lift_by` and `assign_drag::gold_ring`, split out of `lift` and `target`.
- The carried card lifts three quarters of the way over the hovered slot and 18 units up, with a shadow. Its own slot is left as a dashed outline. The slot it would swap with is ringed gold.
- The plate focus ring is hidden while carrying, because it drew over the lifted card.
- Legend: on a carriable plate "Pick up". While carrying: "Move", "Swap" (or "Change" over its own slot), "Cancel".

## Code

- `crates/hst/src/play/main_menu/card_carry.rs` (new).
- `Menu::carry` field.
- Hooks in `menu_confirm_step.rs`, `roster.rs` (`player_columns`), `confirm.rs` (focus ring) and `legend.rs`.
- `HST_MENU=confirm-carry` shot preset, set in `card_carry::demo` and called from `fit_grid`.

## Checked

- Tests `p1_carries_a_player_card_to_another_slot` and `a_carried_card_lifts_over_its_target` in `tests/devices.rs` (21:9 to 9:16, quad pool, legend).
- main_menu tests pass (743).
- The same test also has 1P carry its own card onto 2P's slot when 2P is a human. The two pads trade slots, and the pad now on 1P's slot drives the menus from there, as on the controllers screen once its driver leaves.
- Shots at 1280×720 and 720×1000 are in `context/f31/` (`carry-169c.png`, `carry-tall2.png`). They looked right.

## Split

- F31a: mouse and touch drag on this screen.
- F31b: the character select while players still pick.

## Not verified / not 1:1

- The front-end is ours (PLAN.md: menus don't have to match the original). There is nothing to verify against the game, and the feature has no counterpart in the original.
- After a drop, the existing column slide (`assign_shake.rs`, `columns`) animates both cards from their old slots. So the dropped card briefly jumps from where it was held back to its old slot before sliding over. Not smoothed, because `assign_shake.rs` is outside this task's files. Seen by reasoning, not on screen.
- The keyboard, when it is not 1P, still can't carry unless it drives the strip. The Ready to play? screen only takes the strip driver's presses locally. Unchanged.
- When 1P swaps with another human, that person's controller takes over driving the menus right after the drop. The controllers screen holds the old driver until it leaves the screen (B437); this screen has no such hold, because the drop ends the move. A judgement call, not asked by the task.
- Over a slot the card can't drop on (it would leave 1P's slot without a controller), the legend shows no ✕ and ✕ plays the refusal sound. Carrying is off in a cup, a Challenge or Gauntlet pick and online, where the slots are fixed; two computer players may swap (their picks trade). Both are judgement calls.
- The `--shot` is of our renderer only. No PCSX2 comparison, since the feature is new.
