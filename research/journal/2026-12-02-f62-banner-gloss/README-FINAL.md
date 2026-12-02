# F62: Game, Set, Match! banners get the disc's gloss and a shine

Our Lilita One "Game, Set, Match!" lettering looked flat next to the disc's letters. Option B from concept K13 was
approved on 2026-12-02: the lettering gets the disc's gloss on the zoom-in and the results board, plus a shine that
sweeps across the results board's banner. User 2026-12-02: no gloss and no shine on "Start the Match!" (the original's
had none).

## What changed

- `crates/hst-play/src/play/match_stats/banner_art.rs`: the disc's letters have a near-white row just under every
  upward-facing edge, then a bright yellow row, then the normal fill. The gloss was measured from the disc picture's
  pixels (near-white 254,253,249, then yellow 254,226,95, about one disc pixel each).
  - `Design` has a new `gloss` field: colour and strength stops by depth below the nearest upward edge, in disc
    pixels. White runs to 0.8, yellow sits at 1.2 to 1.8, and it fades out by 2.4.
  - The fills are drawn on their own layer. Each pixel gets gloss from how many covered pixels lie straight above it.
    The layer then goes over the outlines. It stays sharp at any resolution.
  - Every upward edge, not only the cap line: the disc's pixels show the same near-white row under the floor of the
    a's lower counter and on the t's and h's tops, below the cap line.
  - Only GAME_SET_MATCH has the gloss. START_THE_MATCH and the ceremony rows have none.
  - Shine on the results board: a soft white band (half width 28 disc pixels, peak 0.95) crosses the banner left to
    right in 30 ticks. It starts 30 ticks after the end screen opens and then repeats every 240 ticks (4 s). It is timed
    by the end screen's own tick counter, so no RNG or match timing is touched. It whitens letters, outlines and ring
    under it, and keeps the shape. It is off with `--original` and when a texture pack's banner is shown.
- `crates/hst-play/src/play/match_stats.rs`: one line registers the new `sweep` system.
- Zoom-in: no shine was added here. The disc's 3D model already sweeps its own shine across the banner through its white
  glow layer, and F51's glow (our letters in white) plays it the same way in ours. The model now wears its own still
  copy of the banner, so the board's sweep does not show on it twice.

## Checks

- `tools/check.sh -p hst-play banner_art` passes (26 tests), including the new `gloss_on_upward_edges` and
  `shine_sweeps_across`.
- Shots with HST_STATS=4, a disc-only ISO folder and HST_WEATHER=0:
  - Zoom-in, ours against `--original`: sequences in `context/f62/run3n` and `context/f62/run3o`, grids in
    `context/f62/run3n_all.png` and `context/f62/run3o_all.png`.
  - Settled zoom-in side by side: `context/f62/zoom_ab.png`. The gloss band matches the disc's by eye.
  - Results board sweep frames: `context/f62/run4`, grid `context/f62/run4_grid.png` (HST_STATS_PAGE=1).

## Not verified / not 1:1

- The disc's letters also have a darker brown shade inside along the right and lower sides of strokes (a bevel). It is
  not added: the task asked for the gloss band and the sweep only.
- The gloss follows straight-up depth. On steep slopes (the M's diagonals) its band is thinner than on flat tops. This
  matches the disc's pixel art by eye but is not measured exactly.
- The board's sweep is our addition; the original board had no sweep. Its size and speed were copied from the zoom-in
  by eye from shots (about 0.5 s across), not measured from frames. The 4 s repeat is our choice.
- Only one window size and one stats case were shot. This is presentation only, checked by eye (PLAN rendering rule).
