#!/usr/bin/env python3
"""F39: measure the result banners on the user's disc (PNG from tm2png) for our redraw: each word's outline box
(outer edge of the dark outline), the white ring's box, the outline colour and the fill's colour down the letters.

usage: f39_banner_looks.py BANNER.png ROWS.png   (i_gameset_00 tex0, result_gameset05)
Prints numbers only; the art stays on the disc."""
import sys
from collections import Counter

import numpy as np
from PIL import Image


def runs(mask, gap=2):
    out, st, last = [], None, None
    for x, c in enumerate(mask):
        if c:
            if st is None or x - last > gap:
                if st is not None:
                    out.append((st, last))
                st = x
            last = x
    if st is not None:
        out.append((st, last))
    return out


def measure(px, name, stops=9):
    al = px[:, :, 3]
    rgb = px[:, :, :3]
    luma = rgb @ np.array([0.299, 0.587, 0.114])
    ink = al >= 128
    dark = ink & (luma < 70)
    ys = np.where(ink.any(1))[0]
    words = runs(ink.any(0), gap=1)
    print(f"{name}: ring rows {ys.min()}..{ys.max()}")
    edge = Counter(tuple(p) for p in rgb[dark]).most_common(1)[0][0]
    print(f"  outline colour {edge}")
    for (a, b) in words:
        d = dark[:, a:b + 1]
        dy = np.where(d.any(1))[0]
        dx = np.where(d.any(0))[0]
        print(f"  word ring x {a}..{b}  outline box x {a + dx.min()}..{a + dx.max()} y {dy.min()}..{dy.max()}")
    # the fill: inked, not dark, not near white, between dark pixels on its row
    d = dark.any(0)
    top, bot = np.where(dark.any(1))[0][[0, -1]]
    rows = []
    for y in range(top, bot + 1):
        dxs = np.where(dark[y])[0]
        if len(dxs) < 2:
            rows.append(None)
            continue
        sel = [tuple(rgb[y, x]) for x in range(dxs[0], dxs[-1]) if ink[y, x] and luma[y, x] >= 70 and rgb[y, x].min() < 235]
        rows.append(Counter(sel).most_common(1)[0][0] if sel else None)
    for y, c in zip(range(top, bot + 1), rows):
        print(f"  y {y}: {c}")


def main():
    banner = np.array(Image.open(sys.argv[1]).convert("RGBA")).astype(int)
    measure(banner, "banner")
    rows = np.array(Image.open(sys.argv[2]).convert("RGBA")).astype(int)
    for r in range(6):
        measure(rows[r * 80:(r + 1) * 80], f"row {r}")



def stops(px, top, bot, n=7, mode=True):
    """The fill's most common (or mean) colour at n heights from `top` to `bot` (3-row windows), inside the dark outline."""
    al, rgb = px[:, :, 3], px[:, :, :3]
    luma = rgb @ np.array([0.299, 0.587, 0.114])
    dark = (al >= 128) & (luma < 70)
    out = []
    for i in range(n):
        yc = round(top + (bot - top) * i / (n - 1))
        sel = []
        for y in range(yc - 1, yc + 2):
            dxs = np.where(dark[y])[0]
            if len(dxs) >= 2:
                sel += [rgb[y, x] for x in range(dxs[0], dxs[-1]) if al[y, x] >= 250 and luma[y, x] >= 70 and rgb[y, x].min() < 240]
        if not sel:
            out.append(None)
        elif mode == "vivid":
            out.append(vivid(sel))
        elif mode:
            out.append(Counter(tuple(int(v) for v in c) for c in sel).most_common(1)[0][0])
        else:
            out.append(tuple(int(v) for v in np.mean(sel, 0)))
    return out


def vivid(sel):
    """The letters' colour without the gloss and inner shading: of the pixels between the lightest tenth and the
    darkest quarter, the mean of the more saturated half."""
    a = np.array(sel, float)
    luma = a @ np.array([0.299, 0.587, 0.114])
    lo, hi = np.percentile(luma, [25, 90])
    a = a[(luma >= lo) & (luma <= hi)]
    sat = a.max(1) - a.min(1)
    a = a[sat >= np.median(sat)]
    return tuple(int(v) for v in a.mean(0))


if __name__ == "__main__":
    main()
