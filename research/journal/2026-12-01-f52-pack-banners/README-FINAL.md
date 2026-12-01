# F52: texture packs win over the drawn result banners

## What changed

- Texture packs that replace the Game, Set, Match! banner (the i_gameset_00 model's texture) or the result rows sheet
  (result_gameset05) now win over F39's drawn Lilita One banners, as packs already do for the menus' rebuilt sheets (B670).
- `crates/hst-play/src/play/match_stats/banner_art.rs`: the end screen's setup records how texture packs key the two
  disc pictures (`know_banner`, `know_rows`). `banner_ours()` and `rows_ours()` show our drawing only when `--original`
  is not set and no texture pack or texture-replacements file has that picture (`crate::textures::has`, the same check
  as menu_art's B670). They are asked every frame, so turning Texture Replacements or a pack on or off takes effect at once.
- `crates/hst-play/src/play/match_stats.rs`: the end screen's banner falls back to the disc's texture, now made through
  `textures::add_mtl`, so a pack's picture applies to it. Before, it bypassed texture packs even with `--original`.
  The texture is held in a `DiscBanner` resource.
- `crates/hst-play/src/play/match_stats/ceremony.rs`: the ceremony's rows fall back to the `result_gameset05` sheet
  (Tex::Gameset), which already took packs.
- The 3D Game, Set, Match! model in the ceremony already showed a pack's texture (effects load it through
  `textures::add_mtl`), so it is unchanged.

## Checks

- Scratch data folder (HST_DATA) with `mods/texture-replacements` holding blue-tinted 2x copies of the two disc pictures,
  named by their keys. Run with `HST_STATS=4 --play`, shots at 8 s (ceremony) and 14 s (end screen). The pack's blue
  banner and row show. Without a pack, our Lilita One banners show. Images are in `context/f52/`
  (`pack_cer.png`, `pack_end.png`, `ours_cer.png`, `ours_end.png`), not in this journal.
- HST_BG must be unset for the run, because slots turn replacements off.
- `tools/check.sh -p hst-play match_stats`: 27 passed.

## Not verified / not 1:1

- (a) No unit test drives a real pack through `textures::has`. That needs the global replacement state and a pack folder,
  so the pack path is checked by the live shots only.
- (b) A pack's picture is shown at the disc picture's layout, as packs always are.
- (c) The white face circles on the end screen in both shots come from the empty scratch data folder, not from this change.
