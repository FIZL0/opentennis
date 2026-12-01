# F26 Gauntlet: pick your character again before each rung's match

## What
- **Ladder button:** the first button, Play, now opens the normal character select, the
  same roster as the Setup pick, with the run's latest pick ready to keep or change: character, costume and hand swap.
- **Opponent card:** on that select, the opponent card is this rung's drawn computer player, locked and ready. On the
  Setup pick it was a Random card.
- **Back:** ○ on your own card goes back to the Ladder, and the run is unchanged.
- **Ready:** readying the pick does four things, in order:
  1. Stores the pick in the run. Random draws a character now, with its first costume.
  2. If the computer player is the same character as your new pick, redraws it from the same rung. The draw uses the
     same seed and excludes your character.
  3. Saves the run (GauntletSave).
  4. Launches the match.
- **Code:** `crates/hst/src/play/main_menu/gauntlet.rs`, functions `gauntlet_rung_pick` and `gauntlet_rung_picked`.
  `gauntlet_begin_picked` routes to `gauntlet_rung_picked` when a run is under way. `contest.rs` is unchanged apart
  from a test.

## Decisions
- The first rung is picked twice: the Setup pick starts the run, then Play before the match. This is kept
  literal to the task: every rung's match goes through the select.

## Checked
- New test `gauntlet::tests::gauntlet_pick_changes_between_rungs`: win a rung, pick another character onto the
  opponent's, the next match uses it, the opponent is redrawn, the saved run keeps the pick, and back returns to the
  Ladder.
- Updated `main_menu_to_a_run_and_its_end` and `contest::tests::contest_picks_keep_costume_and_hand` for the extra
  select.
- `tools/check.sh -p hst main_menu`: 361 passed.
- Shots in `context/f26/` (not in git): `gauntlet-ladder.png` at 1280x720 and `ladder-tall.png` at 720x900, both made
  with `HST_MENU=gauntlet-ladder tools/shot.sh`. The button briefly read "Pick & play"; reverted to "Play" after review (the task's word), re-shot as `gauntlet-ladder-final.png`.

## Not verified / not 1:1
- Gauntlet is our own mode (front-end, not in the original), so there is nothing to verify against the original.
- If you pick the opponent's character, the opponent card on the select still shows the old opponent until you ready.
  The new one is drawn at launch and shows on the next Ladder only after that match. Accepted on review: the select's
  opponent header already says "Drawn at each rung", and updating the card live would mean hooking the roster's
  cursor moves in contest.rs/roster.rs, outside this change.
- No shot of the rung select itself: there is no `HST_MENU` sample for it.
