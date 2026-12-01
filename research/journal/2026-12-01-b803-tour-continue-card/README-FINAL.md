# B803 Tournament row label, and the saved cup on the Continue screen

**Result: done. The mode list reads "Tournament" again, and a saved cup is resumed from Continue as its own card.** Front-end only.

## Task
The Singles/Doubles/Tournament mode list's Tournament row read "Tournament: Quarterfinals: Computer 6 vs W" when a cup was
saved. That was too long and got cut off. A saved cup had no place of its own on the Continue screen.

## What was done
- Mode list label: the row always reads "Tournament" (`crates/hst/src/play/main_menu.rs`).
- New `crates/hst/src/play/main_menu/continue_cup.rs`: the cup card. It has a gold band "Tournament" with a Ready chip,
  the next round in large type, the next match in a navy pill, "N players", and two fact boxes, ROUND "2 of 3" and
  STILL IN "4 of 8". Its navy foot bar shows Round, Next match and Still in. Resume is labelled "at the semifinals". `Menu` gained `continue_len`, `cup_at`, `resume_cup` and `delete_cup`.
- Continue screen (`continue_screen.rs`): the cup counts as a card, last, after the saved matches. Delete asks
  "Delete this saved tournament?" and clears the saved cup file.
- `tour.rs`: a version counter is bumped on every cup load, save and clear, so the Continue list re-reads the cup.
  Added `saved_cup()` and `forget()`.
- Main menu: the Continue row shows when only a cup is saved. The home list card reads "Tournament · <next match>", with
  the preview words and facts. The clubhouse tagline counts the cup, and the legend shows Resume and Delete on the cup card.

## Choice
Choosing Tournament on the mode list with a cup saved still opens that cup's Standings, as before. That way a saved cup
cannot be lost by accident. Only the label changed.

## Resume
Resume opens the cup's Standings with the saved cup itself (same draw and results), at its next match. A unit test
checks that the next match equals the saved cup's.

## Check
- Unit tests in `continue_cup`: alone resumes, the card sits after the matches, delete keeps the matches, card words.
- `tools/check.sh -p hst main_menu` passes (391 tests).
- HST_MENU shots, kept in `context/b803/` (not committed):
  - `continue-mode-cup`: the mode list with a cup saved reads "Tournament".
  - `continue-screen-cup`: two saved matches plus the cup card, chosen. Checked at 16:9 and at a tall 600x900.
  - `continue-cup`: the main list with only a cup saved.

## Not verified / not 1:1
- Front-end only. Menus are ours, not 1:1 with the original (PLAN, *front-end*), so nothing was compared with the original.
- Not run end to end with a real saved cup on disk through a played match. The resume path is unit tested and was
  checked through the shots.
- The cup has no save time, so its card shows no "Saved ... ago" line, unlike the match cards.
- The cup card sits last regardless of age. The subtitle still says "newest first", which refers to the matches.
