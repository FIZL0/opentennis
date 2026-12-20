# B1175 Steam library art: no pre-F118 logo

`tools/steam/grid.png` (600×900 library cover) and `tools/steam/wide.png` (920×430 wide banner) still had the old logo
baked into the picture. F118 replaced `tools/steam/logo.png` and `icon.png`, not these two composites.

- Reproduced on main before the fix: both files, full size and at 200 px beside `crates/hst/icon/logo.png`, show the
  old logo (light-blue outline, flat ball). `wide.png` also has a hard vertical dark-panel edge at x=430. The check
  "shows the new logo" fails on both. Before copies: `context/b1175/before/`.
- After: the same check passes on both. Side by side in `context/b1175/check.png` (bottom row: before and after cover,
  before and after banner, `logo.png`, each 200 px wide).
- Made by `scripts/compose.py` (this dir, run from the repo root): a crop and resize of a `--no-hud` frame, then
  `crates/hst/icon/logo.png` on top with a blurred shadow of its own outline. No panel, so no edge.
  Crops leave out the "Space Replay" chip that stays visible in cutaways with `--no-hud`, the disc's own blimp and the
  crowd's CLAP word.
- Frames: HUD-off CPU-v-CPU singles via `tools/shot.sh` with `HST_WEATHER=0`, `HST_KEYS` one shot per second from 14 s
  to 140 s, flags `--no-hud --play --singles --pads -,-,-,-`. Cover: `HST_SIZE="600 900" --court 5 --chars 1,1`, frame at
  19 s. Banner: `HST_SIZE="1380 645" --court 2 --chars 11,11`, frame at 41 s. The same character on both sides, so every
  cutaway shows them. Binary: the slot's `target/release/hst` built 2026-12-19 16:39, not rebuilt for this task. Raw
  frames: `context/b1175/grid3`, `context/b1175/wide3` (not in git).
- Why F118 missed it: its check was "thumbnails of each output, cargo build of hst", so it only looked at files it had
  generated. Its files list did not name `tools/steam`. The composites have the logo baked into a picture, so they were
  never an output to look at, and no build fails on a picture.
- `tools/steam/add-to-steam.sh` copies by the same names, so it needs no change. People who already added the game to
  Steam get the new art by re-running it.
- Follow-up for the cutaway HUD leaks (the "Space Replay" chip and a round balloon above a head with `--no-hud`): filed
  as a new task, not fixed here.

## Not verified / not 1:1

- Not looked at inside Steam itself, only as images at library size.
- Nothing to compare with the original game: this is our own art, not a port.
