# B845 — the 3D Game, Set, Match! zoom-in always wears our banner

With the user's texture pack installed, the ceremony's 3D banner (`i_gameset_00`) showed the pack's upscale of the
disc art while the results board showed our Lilita One banner. F51's `dress` gave the whole model to the pack if it
replaced either of the model's pictures (banner or glow layer, `banner_ours() && !packed(2)`).

## Change

- `crates/hst-play/src/play/match_stats/banner_art.rs` `dress`: the model wears our banner and glow whenever `on()`
  (not `--original`, `menu_art::OFF`); texture packs no longer win on this model.
- The glow layer's pack key was only used for that branch: removed `know_glow` and the third `PACK_KEYS` slot, and
  its call in `match_stats.rs`. The end screen banner's and rows' pack keys (`banner_ours`, `rows_ours`) stay as F52
  made them.

## Check

- `cargo build --release -p hst`; shots with the user's mods (HST_DATA=~/.local/share/hst, HST_STATS=4):
  `context/b845/fix/z7.png` (zoom-in: Lilita One, same letter shapes as the board in `context/b845/fix/end.png`),
  `context/b845/fix/z8.png`.
- `--original`: `context/b845/orig/z7.png` shows the disc's glossy letters, as before.
- `tools/check.sh -p hst-play match_stats` passes.

## Not verified / not 1:1

- Only one stats case (HST_STATS=4) and one pack set (the user's) shot; other aspect ratios not shot.
- A pack that replaces the end screen's 2D banner still wins on the results board (F52, unchanged), so with such a
  pack the board and the zoom-in differ the other way round. Not the case with the user's packs.
- Presentation only: by eye, no capture comparison (PLAN rendering rule).
