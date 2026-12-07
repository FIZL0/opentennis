# B974: 2D warp face for texture-face mods

Question: can a texture face (a mod's face drawn as a texture, not a morph) move like HST's morphs, so
blinks and smiles ease in instead of snapping to the target texture?

Verdict: **NO.** Smears and ghost irises in blink and joy; mouths never open. Not adopted. Mod standard unchanged.

## Setup

- Mod: `getagrip_pc00_emi` (Emi). Face textures are 64x128 RGBA, half-face mirrored.
- Channels used: `blink_eye`, `joy_eye`, `anger_eye`, `sorrow_eye`, `doki_eye`. As the game keeps them, an
  emotion's `_mouth` is skipped when its `_eye` has a texture.
- Offline script: `research/journal/2026-12-07-b974-warp-face/scripts/b974_face_flow.py`
  (`uv run --no-project --with opencv-python-headless --with pillow python research/journal/2026-12-07-b974-warp-face/scripts/b974_face_flow.py MOD_DIR OUT_DIR`).
  Per channel it computes a flow field from neutral to that channel's face on a 4x upscale (OpenCV DIS medium by
  default; `B974_FLOW=farneback` for Farneback). Writes `neutral.png`, `<channel>.flow` (f32 pairs per texel),
  and `preview.png` (2D warp rows against snap rows).
- In game: `crates/hst-base/src/character/face_warp.rs`, hooked into `texture_faces` in `character.rs` (new fn
  `warp_face`). Debug-only env switches:
  - `HST_FACE_WARP=DIR` draws a texture face as the warped neutral from the script's output folder.
  - `HST_FACE_WEIGHTS=blink_eye=0.333,...` holds channel weights (all others 0) for `--shot` frames, snap or warp.
  - Without them nothing changes. Stock faces have no texture face, and replays are untouched (the code only
    picks a texture).
- Warp math: bilinear per texel, wrapping like the face sampler, drawn into a per-rig image that is redrawn only
  when the weights change. Sample position is `uv + sum(weight_k * flow_k)` with weights from the donor's `.MOR`
  tracks. No hold or blink-gap pacing.
- Camera for shots: `HST_EYE="0,-1.13,1.5,0,0,-1,0,1,0,0.15"` with
  `tools/shot.sh OUT --mod ~/.local/share/hst/mods/hst-mods/getagrip_pc00_emi`.

## Offline numbers (mean abs error vs target, per texel)

Format: warp at weight 1 vs neutral.

| Channel | DIS warp | Neutral | Farneback warp |
|---|---|---|---|
| blink | 0.020 | 0.045 | 0.041 |
| joy | 0.022 | 0.067 | 0.047 |
| anger | 0.017 | 0.037 | 0.026 |
| sorrow | 0.025 | 0.061 | 0.060 |
| doki | 0.023 | 0.061 | 0.039 |

The low means are mostly skin, which hides the artefacts. Farneback is barely closer than neutral.

## Frames (what the shots show)

Comparison sheets: top row is today's snap, bottom row is the warp, at weights 0, 1/3, 2/3, 1. The snap row is
the reproduction of today's behaviour: neutral at 0 and 1/3, the whole channel texture at 2/3 and 1 (today's
swap at half weight).

- **Blink:** the iris tears into brown and white shards at 1/3. At 2/3 and 1 the eye area is a smeared skin patch
  ringed with black and brown fragments. Never a clean closed lash line: ghost irises.
- **Joy:** eyes become a squashed, torn iris under a lash curve, never the closed ^ ^ eyes. The mouth only
  stretches the neutral lip line into a blurry pale grin with a fake "teeth" band. The open red mouth with teeth
  never appears.
- **Anger (DIS):** brows tilt and that part reads fine. Eyes and brows break into jagged edges at weight 1. The
  open shouting mouth never appears, just a wobbly lip line.
- **Farneback:** smooth, no tearing, but barely moves. The eye shifts and never closes; mouths never open.

## Why it fails

A warp can only move pixels that exist in the neutral face. A closed eye, teeth and a red mouth interior are not
in the neutral texture, so a warp cannot make them. An iris that has to vanish can only be squashed or torn apart.
A smooth flow avoids the tearing but cannot create the missing content.

## Not verified / not 1:1

- HST's real morph faces were not compared side by side. Texture faces are a mod-only feature with no original
  counterpart.
- Only Emi was tested. Other Get a Grip faces share the art style, so the same limits likely apply, but they were
  not shot.
- The warp runs on the CPU per texel, not in the face shader. A shader would sample at screen resolution; on a
  64x128 texture the difference is invisible next to the artefacts. `gs.rs` and `gs.wesl` stay untouched so the
  prototype does not touch the shared draw path.
- Weights were held by `HST_FACE_WEIGHTS` for the shots. The moving version (weights through the donor's `.MOR`
  tracks in a real match) was not checked, because the held frames already failed.

## Options (not done, for the user to choose; no task filed)

- A warp that crossfades into the target texture over the second half of the move.
- Extra hand-made in-between textures per channel.

## Captures (git-ignored, in `context/`)

- `context/b974/blink_eye_snap_vs_warp.png`, `joy_eye_snap_vs_warp.png`, `anger_eye_snap_vs_warp.png`
- Raw frames: `context/b974/shots/{snap,warp}_<channel>_<w>.png`
- Offline previews: `context/b974/warp/preview.png` (DIS), `context/b974/warp_fb/preview.png` (Farneback)

## Status

Prototype only, behind debug env switches. No mod-standard change until the user picks an option above.
