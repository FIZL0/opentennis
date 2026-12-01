# F39: crisp result banners in Lilita One

User, 2026-12-01: picked option A of the K6 concept (Lilita One banners).

## What changed

- The blurry disc "Game, Set, Match!" banner on the end screen (a 256x64 texture of the i_gameset_00 model, drawn
  flat) and the ceremony's result rows (256x80: Domination, Annihilation, Victory, Defeat, Narrow Win, Narrow Loss)
  are now drawn in Lilita One. Before, the rows were our own M PLUS Rounded stamps (B141a).
- New `crates/hst-play/src/play/match_stats/banner_art.rs`. Each word is fitted to the outer box of its dark outline
  on the disc picture: width, cap top to baseline, with commas hanging below. Fill is a multi-stop vertical gradient;
  dark outline 2 disc px; white ring 2 px on the banner, 3 px on the rows.
- Stops for the banner are its palette colours: cream 245,228,184 → light gold 254,226,95 → gold 238,197,39 → orange
  231,159,28 → 224,128,23 → darker band 220,100,18 → lighter orange at the foot. The rows use the `vivid` pick (mean of
  the more saturated half of mid-luma fill pixels).
- Images are redrawn whenever the window's physical pixels per 448-unit screen change (scale rounded up to a quarter),
  so they are drawn at the screen's own resolution (4.82x at 4K).
- `--original` keeps the disc's pictures.
- The old M PLUS stamps of `result_gameset05` were removed from `menu_art.rs` (no longer drawn).
- Measurements: `research/journal/2026-12-01-f39-crisp-banners/scripts/f39_banner_looks.py` reads PNGs made by `tm2png` from the user's disc and prints word boxes,
  outline colour and fill colours per height. Word boxes (disc px, outline outer edge): Game 4–89, Set 97–151,
  Match! 160–252, cap 23–50.
- Tests: `banner_art::tests` (`words_fill_their_boxes` at 1x and 5x, `letter_height_and_hanging_commas`, colours,
  `save_pngs` via `HST_BANNER_ART=DIR`). The ceremony `banner_and_plate` test is updated.

## Checks

- End screen, `HST_STATS=4 --play --shot-at 14`, before and after: same placement and size, now sharp.
  `context/f39/before.png`, `context/f39/after.png`, crop `context/f39/banner_ab.png`.
- Ceremony rows, `--shot-at 8`: `context/f39/cer_before.png`, `context/f39/cer_after.png`. Disc rows against ours:
  `context/f39/rows_cmp.png`.
- Images stay in `context/`, not in this journal.

## Not verified / not 1:1

- (a) Lilita One's letter shapes differ from the disc's hand-drawn letters. The rows are condensed capitals; Lilita is
  squeezed horizontally to the same width. This is by design of the task.
- (b) The disc rows have a glossy inner highlight and shading per letter. Ours replaces that with a smooth vertical
  gradient.
- (c) The ceremony's 3D "Game, Set, Match!" model (the zoom-in before the end screen, i_gameset_00 model) still uses the
  disc's texture. Not in this task's scope; filed as F51.
- (d) Texture packs that replace i_gameset_00 or result_gameset05 are no longer shown for these banners. Our drawing
  wins unless `--original` is set; filed as F52.
- (e) On the end screen the board is shrunk to fit (factor under 1), so the banner is drawn at the screen unit scale
  and minified slightly by the GPU, not drawn at exactly its on-screen size.
