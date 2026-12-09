# B1070a: Continue screen shows the saved costumes

Task B1070a is the rest of B1070 ("Continue cards show the wrong costume on player faces"). B1070's code had landed
(commit 7189ca79): cards draw each face in the save's picked costume, `previews.rs` bakes and reads those costume
faces, and the test `faces_wear_the_saved_outfits` in `continue_list_tests.rs` covers it. The one missing piece was the
brief's second check: a shot of the Continue screen matching the costumes picked. This task makes no code change.

## Reproduction

- Built the tree before B1070 (7189ca79^) in a scratch worktree, with the `continue-screen` sample's newest save given
  outfits [2, 1] (as the B1070 sample now does).
- Shot with `HST_MENU=continue-screen tools/shot.sh … --shot-at 12`.
- Before: the first card's Carol has red hair and Will a blonde headband, i.e. their first costumes. The save is ignored.
- After (current branch, same command): Carol has brown hair and Will an orange headband, the costumes picked.

Shots are in `context/b1070a/run1/` (`before.png`, `after.png`, `before-card.png`, `after-card.png` crops).

## Checks

- `tools/check.sh -p hst faces_wear_the_saved_outfits`: passes.

## Not verified / not 1:1

- The shot uses the menu's built-in sample save, not a save written by a real match where a costume was picked. The
  save stores the same outfits field, so the read path is the same, but it was not driven end to end.
- The Continue screen is our own front-end, so there is no original to compare against. The check is by eye.
