# F102: in-match pop-ups in the game's own lettering

Task F102 (user 2026-12-07, from the F100 review). The person decided during the run: yes, switch the in-match pop-ups
to the game's own pictures. In-match pop-up words now come from the disc, or from the HD pack when hst_hd is installed.

Kept as ours: the pause menu, main menu and options text (M PLUS), player names, COM, A Team and B Team (`inpane_team`
labels), and the "Score to win…" hints (`i_gameinfo_00`).

The person first said to keep "Games:" and "Sets:" as ours, then changed their mind: the mini score tags
(`inpane_mini0`, `inpane_mini1`) switch too. They also asked for a new HD "Set" picture, since the pack never had one.

## What changed

- `crates/hst-play/src/play/menu_art.rs`: the M PLUS Rounded ExtraBold stamps are dropped from `result_game`,
  `result_set`, `result_verblue`, `result_verred` (the Server and Receiver tags, not A/B Team), `result_gameset03`,
  `inpane_mini0`, `inpane_mini1`, `inpane_tiebreak02`, `inpane_finish00` to `inpane_finish03`, `inpane_finish`,
  `inpane_match`, `inpane_set`, `inpane_counter`, `inpane_speed00` and `inpane_start02`. Their now-unused looks and cell
  tables are removed too. Those sheets are now the disc's pictures, or a texture pack's.
- Kept: `inpane_start01` (the intro's Sets and Games labels and digits 1 to 6; not on the task's list),
  `i_gameinfo_00`, `inpane_team`, `inpane_p`, `inpane_dani`, `inpane_pause02`, and the menu sheets.
- New test `pop_ups_are_the_discs`. `stamps_and_icons_ink_their_cells` now checks the intro's digit cells instead of
  the removed speed digits.

## hst_hd pack

- Copied back into the installed pack (`~/.local/share/hst/mods/hst_hd/textures`, same paths) from
  `context/archive/hst_hd-1.0-store/textures`: `result_game`, `result_verBlue`, `result_verRed`, `inpane_tiebreak02`,
  `inpane_finish`, `inpane_finish00` to `inpane_finish03`, `inpane_match`, `inpane_Counter`, and `inpane_speed00`.
  The SAITOU/HSMODE copy of `inpane_speed00` came from `context/archive/hst-hd-1.0-unused`.
  `result_gameset03` and `inpane_start02` were already in the pack.
- Made new: `result_set` and `inpane_set` ("Set Point"). The pack never had either, so they are new upscales from
  `mods/textures-src` through `tools/chainner/upscale.chn` with 4xHDcube4, via `upscale_mods.upscale()`, exactly 4x.
  Check of the pipeline: re-running `result_game` the same way matched the pack's own `result_game` within a mean alpha
  difference of 1.5 levels.
- `inpane_mini0` and `inpane_mini1`: the archived HD pictures had their white outline at about half alpha (roughly
  100 to 130, where the disc has about 224 or more), which left a grey halo over the court. Both were remade from the
  disc pictures with the same chain instead. The outline is now solid.
- 4391 files became 4408. Version 1.6 became 1.7.
- Uploaded with the store_upload ignored test: passed. One commit, "Update mod Hot Shots Tennis HD (hst_hd)", on store
  PR #151 at 2026-12-07 13:22 UTC. Its meta.json says version 1.7 (1 639 999 937 bytes).

## Checks

- `tools/shot.sh` all-CPU doubles `--play` runs, with `HST_WEATHER_SEED=1234`, `HST_INTRO=1`, a shot every few seconds
  up to 55 s, and `HST_ASSET_LOG` on. Run with the pack (`HST_DATA=~/.local/share/hst`) and without (a data folder with
  only an ISO symlink). Shots are in `context/f102/run2/`.
- With the pack, the asset log has tex-pack lines for every switched sheet, including `result_set`, `inpane_set` and
  `inpane_mini0` and `inpane_mini1`. Without the pack, it has none.
- Seen on screen both ways: the serve speed (88 mph), Return Ace, and the Sets and Games tags. They are the game's
  lettering: sharp with the pack, the disc's softer picture without. A Team, B Team, COM and player names stay ours.
- `tools/check.sh -p hst-play menu_art`: 8 passed.

## Not verified / not 1:1

- Not caught on screen in the 55 s runs: Game, Set, Match Point, Set Point, Tie break, Counter, Service Ace, Smash Ace,
  On the Line, the Server and Receiver tags, the result board's sets, and the intro's Set digits. Nothing forces them at
  a set time. They were checked through the asset log and the pictures themselves.
- Not compared against PCSX2 captures at the same moment. Rendering only has to look right.
- With the pack on, `inpane_start01` (the intro's "Sets" and "Games" and digits) already shows the pack's picture, since
  B670. So those words are the game's lettering with the pack, and ours without. Not changed here; not on the task's list.
- `result_set`, `inpane_set` and the minis are new upscales, not the pack's original 1.0 files. They may look slightly
  different from the rest of the pack.
