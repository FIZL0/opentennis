# B851: "Start the Match!" uses our banner even with a texture pack

User, 2026-12-02: with the HD texture pack installed, the match intro's "Start the Match!" still showed the pack's
copy of the disc picture, not B835's sharp banner.

## What changed

- `banner_art.rs` `dress_start`: the intro model wears our words whenever ours are on (not `--original`). The
  texture-pack check and the pack key `StartWords` kept for it are gone; same rule as B845 gave the end banner's
  3D model.
- `intro.rs`: `StartWords::new` no longer takes the disc texture (only used for that key).

## Checks

- `tools/done.sh` tests of hst-play (banner_art, intro).

## Not verified / not 1:1

- No in-game shot taken: a two-line change of the same kind as B845, which was checked with shots against the
  user's mods folder. `--original` still restores the materials' own pictures (the disc's, or a pack's).
