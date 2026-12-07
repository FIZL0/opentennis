# F100: original lettering in and after a match, no look-alike fonts

Task F100 (user 2026-12-06, from concept K21; the person picked that Game, Set, Match! also uses the original picture).
In and after a match, the lettering is the game's own pictures, the HD pack's when hst_hd is installed. No look-alike
fonts there any more. Menu letters are unchanged.

## What changed

- `crates/hst-play/src/play/match_stats/banner_art.rs` is gone. It held the Lilita One redraws of F39, F51, F52, F62,
  B835 and B845.
- The end screen's Game, Set, Match! always uses the disc's `i_gameset_00` picture. It is keyed for texture packs
  through `textures::add_mtl`, so hst_hd's picture shows.
- The ceremony's result rows (Domination or Annihilation, Victory or Defeat, Narrow Win or Loss) always use rows of
  `result_gameset05` (Tex::Gameset).
- The 3D zoom-in banner model keeps its own disc or pack materials.
- The intro's Start the Match! model keeps the disc's picture, or the pack's.
- The results board's shine sweep (F62, ours) is gone. It was ours, not the original's board.
- `--original` no longer changes these banners. It is the only path left for them.
- The Lilita One font files are deleted, and so is their line in CREDITS.md.
- `crates/hst-play/src/play/menu_art.rs`: the M PLUS Rounded ExtraBold stamps on `result_gameset01` and `result_gameset02`
  (score digits: past set green, current set orange) and on `inpane_pause00` and `inpane_pause01` (pause board points
  0, 15, 30, 40, D, A and tiebreak digits) are dropped. Those sheets are now the disc's, or the pack's.
- Other in-match stamps stay: the Game and Set words, Match Point, Ace and the rest, `result_gameset03` sets, and the
  `inpane_pause02` rules line. They were not in the task's list. With hst_hd on, a pack picture already wins over a stamp.

## hst_hd pack

- Copied `result_gameset01`, `result_gameset02`, `result_gameset03`, `result_gameset05`, `inpane_pause00`,
  `inpane_pause01` and `inpane_pause02` back into the installed pack (`~/.local/share/hst/mods/hst_hd`) from
  `context/archive/hst_hd-1.0-store/textures`, at the same paths.
- Version bumped 1.5 to 1.6.
- Uploaded with the store_upload ignored test, as one commit on the uploader's open PR. Outcome: test passed; the store PR #151 got one commit "Update mod Hot Shots Tennis HD (hst_hd)" (2026-12-07 04:46 UTC), its meta.json says version 1.6 (1 635 955 097 bytes).

## Checks

- `tools/shot.sh --shot` runs with `HST_WEATHER_SEED=1234` and `HST_BG` unset, both with the pack
  (`HST_DATA=~/.local/share/hst`) and without (a scratch data folder with only an ISO symlink).
- Ceremony (`HST_STATS=4 --play`, shot at 8 s): the NARROW WIN row is sharp with the HD pack, and the disc's soft one
  without. The lettering is the same.
- End screen (`--shot-at 14`): the disc's Game, Set, Match! shows both ways, sharper with HD. The green 0-0 set digits
  are original.
- A point pop-up ("15") and the pause board (Escape) in an all-CPU match: original digits both ways.
- Shots are in `context/f100/`, not in git.
- Tests: `tools/check.sh -p hst-play match_stats` (32), `menu_art` (7) and `intro` (5) passed. The ceremony test now
  expects row 2 of the disc sheet.

## Not verified / not 1:1

- (a) Not compared against PCSX2 captures of the original at the same moment. Only compared against the disc's and the
  HD pictures themselves. Rendering only has to look right.
- (b) The pause board shot caught no points column (between points). So `inpane_pause00` and `inpane_pause01` were seen
  only through the point pop-up and the code path, not on the board itself.
- (c) The white face circles in the no-pack shots come from the empty scratch data folder, not from this change.
- (d) The results board no longer sweeps a shine across Game, Set, Match!. That sweep was ours, not the original's board.

## Review

- The spec review asked whether the other in-match pop-up words (Game, Set, Match Point, Ace, Counter, speed digits…)
  count as "point words / umpire calls". F100's retire list and pack list name only the score digits, points and
  banners, so those stamps stay; filed as F102 (ask the person, then retire them and restore their HD pictures).
- The results board's shine sweep went with banner_art.rs: it was drawn onto our banner, so it can't stay without it.
