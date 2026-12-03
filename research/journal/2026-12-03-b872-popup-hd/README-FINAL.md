# B872: point pop-ups and timing balloons use the HD texture pack

The user saw that the sweat drop over a player's head stayed low-res with the HD pack on.

## Cause
There were two gaps, one on our side and one in the pack:
- Game: the point pop-ups (`play/surprise.rs`: "!", sweat drop, "...", swirl, skull) and the timing balloons
  (`play.rs` `balloon_art`: bunny, turtle, note, sweet) were made with a plain `images.add`. That skips the
  texture-replacement lookup, so no pack could ever replace them.
- Pack: hst_hd had no files for these 9 textures. Of the dump's `AZUMA/C_EFF/EFFCT/data/azuma/panel`, the pack was
  also missing `e_dosa`, `e_suka` and `pakon/`. Nothing of ours draws those today, so I left them out.

## Changes
- Both places now go through `textures::add_tim2`. The RGBA is moved out of the decoded picture: the key and the
  names are taken from the texels and CLUT, so nothing needs a copy.
- Pack: the 9 native-size sources from `mods/textures-src` (alpha already expanded to 0–255, the same as the pack's
  other EFFCT files) went through `tools/chainner/upscale.chn` with 4xHDcube4, via `upscale_mods.upscale()`. They all
  came out at exactly 4× (256², and 1600×320 for the swirl). I copied them into the installed
  `~/.local/share/hst/mods/hst_hd/textures/AZUMA/C_EFF/EFFCT/data/azuma/panel/` (4375 → 4384 files) and bumped
  `mod.json` 1.4 → 1.5. Not uploaded to the store: the store still lists 1.4.

## Verification
- `context/b872/run1`: an all-CPU `--play --shot` with `HST_ASSET_LOG`, with the user's settings (hst_hd on,
  upscaled textures on). The log has `tex-pack` lines for all 9 new files, so every pop-up and balloon is now
  drawn from the pack.
- Looked at the upscaled sweat drop: clean edges, no artefacts.
- `tools/check.sh -p hst-play surprise` passes.

## Not verified / not 1:1
- I didn't take a screenshot of a pop-up on screen during a match. Nothing can force one at a set time. The asset
  log shows that the pack images are the ones in use.
- Presentation only (PLAN): compared by eye, no proof needed.
