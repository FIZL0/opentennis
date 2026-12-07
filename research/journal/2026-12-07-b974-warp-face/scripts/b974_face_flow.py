#!/usr/bin/env python3
"""B974: warp-face prototype, offline half. For a texture-face mod (standard §4b, face.json), compute per channel a
flow field from the neutral face to that channel's face, so the game can draw a channel at weight w as the neutral
texture sampled at uv + w * flow (a blink that closes, a smile that grows) instead of swapping whole textures.

Usage (OpenCV is not in the base python; uv fetches it):
  uv run --no-project --with opencv-python-headless --with pillow python research/journal/2026-12-07-b974-warp-face/scripts/b974_face_flow.py MOD_DIR OUT_DIR

B974_FLOW=farneback picks OpenCV's Farneback flow (smoother) over DIS.

OUT_DIR gets neutral.png (the mod's neutral face), <channel>.flow per channel with its own texture (little-endian
f32 pairs, row by row, top row first: per texel of the neutral face's size, the offset in texels to read the neutral
face at), and preview.png: per channel a row of the 2D warp at weights 0, 1/3, 2/3, 1, then the snap (neutral below
1/2, the channel's texture from 1/2) at the same weights, then the target. The game reads OUT_DIR with
HST_FACE_WARP=OUT_DIR (crates/hst-base/src/character.rs, `face_warp`)."""
import json, os, struct, sys
import cv2
import numpy as np
from PIL import Image

METHOD = os.environ.get('B974_FLOW', 'dis')  # dis (default) or farneback
SCALE = 4  # the faces are 64x128: flow is found on a 4x upscale, then brought back to texels


def load(path):
    return np.asarray(Image.open(path).convert('RGBA'), dtype=np.float32) / 255.0


def flow(neutral, target):
    """Per texel of `target`, where in `neutral` its colour comes from (texel offsets), found on a 4x upscale."""
    h, w = neutral.shape[:2]
    up = lambda im: cv2.resize((im[..., :3] @ [0.299, 0.587, 0.114] * 255).astype(np.uint8), (w * SCALE, h * SCALE), interpolation=cv2.INTER_CUBIC)
    if METHOD == 'farneback':  # smoother: big windows, many levels
        f = cv2.calcOpticalFlowFarneback(up(target), up(neutral), None, 0.5, 5, 31, 10, 7, 1.5, 0)
    else:
        f = cv2.DISOpticalFlow_create(cv2.DISOPTICAL_FLOW_PRESET_MEDIUM).calc(up(target), up(neutral), None)
    return cv2.resize(f, (w, h), interpolation=cv2.INTER_AREA) / SCALE


def warp(neutral, f, weight):
    """`neutral` read at each texel + weight * f, bilinear, wrapping (the game's face sampler repeats)."""
    h, w = neutral.shape[:2]
    gx, gy = np.meshgrid(np.arange(w, dtype=np.float32), np.arange(h, dtype=np.float32))
    mx, my = gx + weight * f[..., 0], gy + weight * f[..., 1]
    return cv2.remap(neutral, mx, my, cv2.INTER_LINEAR, borderMode=cv2.BORDER_WRAP)


def main():
    mod, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    face = json.load(open(os.path.join(mod, 'face.json')))
    chans = face['channels']
    neutral = load(os.path.join(mod, face['neutral']))
    Image.fromarray((neutral * 255).round().astype(np.uint8)).save(os.path.join(out, 'neutral.png'))
    rows = []
    weights = [0, 1 / 3, 2 / 3, 1]
    for name, path in chans.items():
        if not isinstance(path, str):
            continue
        # as the game: an emotion's mouth only counts when the emotion has no eye texture of its own
        if name.endswith('_mouth') and isinstance(chans.get(name[:-6] + '_eye'), str):
            continue
        target = load(os.path.join(mod, path))
        f = flow(neutral, target)
        with open(os.path.join(out, name + '.flow'), 'wb') as fh:
            fh.write(f.astype('<f4').tobytes())
        err = np.abs(warp(neutral, f, 1)[..., :3] - target[..., :3]).mean()
        print(f'{name}: max flow {np.abs(f).max():.1f} texels, mean |warp(1) - target| {err:.3f} (neutral vs target {np.abs(neutral - target)[..., :3].mean():.3f})')
        row = [warp(neutral, f, x) for x in weights] + [target if x >= 0.5 else neutral for x in weights] + [target]
        rows.append(np.concatenate(row, axis=1))
    sheet = (np.concatenate(rows, axis=0) * 255).round().astype(np.uint8)
    Image.fromarray(sheet).resize((sheet.shape[1] * 2, sheet.shape[0] * 2), Image.NEAREST).save(os.path.join(out, 'preview.png'))


if __name__ == '__main__':
    main()
