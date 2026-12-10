# B1077: costume pill shows its T-shirt again

The Character Select costume pill had no shirt icon. F132 swapped its drawn T-shirt for a white-set icon, and F138 then removed that icon, so the pill was left empty. The pill now draws the pre-F132 T-shirt again. The other F132 icons (Settings, Copy link, Public/Private, favorite, Hear voice) stay as they are.

## Cause

- F132 changed the costume pill's shirt from a drawn T-shirt (in the seat's colour, ink outline, neck cut in the pill grey) to a white-set icon.
- F138 removed that icon, so the pill had no shirt at all.
- Reproduced with `HST_MENU=roster2 tools/shot.sh` on the branch base: `context/b1077/run1/before.png`. Neither Costume pill shows a shirt.

## What changed

- **`crates/hst/src/play/main_menu/roster/pills.rs`.** The T-shirt drawing is a private function again, as it was before F132 (F132 had deleted it from `main_menu.rs`). It uses the same size, position, colours and pill width maths as at `2ccdad85^`. The seat colour comes from `seat(p)` inside `pills`, so the `pills` signature and `roster.rs` are unchanged.

## Checked

- Built `2ccdad85^` in a scratch worktree and took the same `HST_MENU=roster2` shot: `context/b1077/run1/pre-f132.png`.
- The costume pill crops (`pre-f132-pill.png` and `after-pill.png`) are byte-identical.
- On the whole screen, the only differing pixels are in the favorite star (box 941,484 to 978,522), which is F132's kept icon.
- `tools/check.sh -p hst roster`: 29 tests passed.

## Not verified / not 1:1

- Nothing is left unverified for this change.
- Front-end UI is ours to design, so nothing is compared with the original game.
- Only a 1280x720 shot was compared. Other aspect ratios use the same layout code as before F132.
