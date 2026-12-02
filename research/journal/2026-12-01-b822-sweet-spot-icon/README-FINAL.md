# B822 — Sweet Spot Hits row: the in-match balloon instead of the sheet's note icon

User 2026-12-01: the match stats screen's Sweet Spot Hits row showed the disc sheet's tiny, blurry pink note icon
left of the name (`result_status01`).

## What changed

- **menu_art**: the STATS labels gain an empty label over the icon's ink box (x 0, y 226, 22×22 on the disc sheet),
  so the rebuild erases the icon and sets no text there. New `menu_art::rebuilds(data, name)` says whether a sheet
  is redrawn as ours (not `--original`, not replaced by a texture pack).
- **match_stats**: `layout` adds a `Tex::Sweet` quad at the icon's spot and size: the whole 64×64 sweet balloon
  (`BalloonArt`'s, the same art as the over-head balloon). It sits at the row name's x +0, y +2, 22×22, and comes
  after the name so it draws over it. The end screen (`draw`) and the pause screen's stats board
  (`pause_board::build`, which uses the same layout) both show it.
- Only when the stats sheet is ours (`SweetOurs` resource, set at setup). With `--original` or a pack's sheet,
  the sheet's own icon stays and no balloon is drawn.
- **Test**: `match_stats::tests::sweet_balloon` (one balloon, at the icon box, after the row name).

## Checked

- `HST_STATS=4 HST_STATS_PAGE=1 tools/shot.sh … --play --pads -,-,-,- --shot-at 9` at 1280×720 and 640×720 windows:
  the balloon is crisp, no remnant of the old icon, and it scales with the board.
- Shots in `context/b822/run1/`.

## Not verified / not 1:1

- The balloon (64×64 with a tail below) is fitted into the old icon's 22×22 box, so its circle is a little smaller
  than the old icon's and sits slightly higher. This is a deliberate design choice: front-end screens don't have
  to match the original.
- The balloon texture has no mipmaps, so at very small windows it is minified straight from 64 px. It looked fine
  at 640×720.
- The `--original` and texture-pack paths are checked by code only, with no shot.
