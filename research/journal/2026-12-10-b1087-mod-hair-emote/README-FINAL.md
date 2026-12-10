# B1087 Mod hair and head pieces stay in place through point-end emotes

## Bug

- Report from an iOS player on build 2.5.0 (58c1256): a character mod's point-won emote on one costume (Allan, c07) left the hair mesh off the skull and forward of it.

## Cause

- A mod's `motions.glb` is made on one costume (c00) and keys joints by name for every costume.
- On this mod, costumes c04–c07 number two head helper nodes the other way round from c00–c03: node12 (the hair is skinned to it) and node13 (the shades) have swapped rest poses. Rest positions differ by (-0.256,0,0.015) vs (-0.311,0,-0.008), and the rest rotations are 144° apart.
- The reaction clips (the point-won emotes and their takes) key every helper node at the c00 rest pose. On c04–c07 the hair node was therefore turned 144° on its pivot for the whole emote.
- Not spring bones (this mod has none), not head scale, not morphs.
- A scan of all installed mods found the same kind of mismatch in a number of others: helper joints whose name matches the motions file but whose rest differs, turned 30–180° by keys that hold the motions file's rest. Some hang from a different parent in the costume than in the motions file.

## Fix

- New `crates/hst-base/src/mods/motion_rest.rs`, called from `own_motions` in `crates/hst-base/src/mods.rs`.
- Each track moves its joint from the motions file's rest by what it keys, starting from the costume's own rest:
  - rotation key k becomes k · fileRest⁻¹ · ownRest;
  - translation t becomes t − fileRest + ownRest.
- Joints that rest alike keep their keys exactly.
- A joint that hangs from a different parent in the costume than in the motions file is treated as a different joint: its track is dropped and it holds its own rest.

## Tests

- Reproduced on main: `crates/hst-base/src/mods/motion_rest_tests.rs` `the_hair_stays_at_rest_through_every_emote` failed ("costume 7: the hair turned 143.88445° off its rest").
- Same test passes with the fix.
- Unit tests in `motion_rest.rs`.
- `tools/check.sh -p hst-base mods`: 78 passed. `tools/check.sh -p hst-base spring`: 4 passed.

## Visual

- The bug report's recording could not be replayed to the moment: the player used touch, and touch input is not recorded, so replay stalls at the first serve.
- Stand-in: the same match setup (court 7, Allan c07 vs a CPU opponent, all CPU) run with `--shot`.
- Before (old build): `context/b1087/before-emote.png`. Hair rotated off the head and hanging over the face, as in the report.
- After: `context/b1087/after-emote-30.png` and `context/b1087/after-emote-40.png`. Hair on the head, shades on top.
- Side by side: `context/b1087/before-after.png`.

## Not verified / not 1:1

- The exact recorded moment was not replayed (see Visual); the staged match stands in for it.
- Only Allan was checked by eye. The other mods with the mismatch are covered by the rule and the scan, not by screenshots.
- For a helper joint that a clip really animates and whose rest differs, playing the motion on the costume's own rest is a reasonable reading. It is not checked against the source game.
- Mod presentation needs no 1:1 proof against the original game (PLAN.md).
