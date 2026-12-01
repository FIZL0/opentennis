#!/usr/bin/env python3
"""Bakes the menu backdrops (F50, concept K11 round 2) into crates/hst/assets/backdrops/: three NASA astronaut photos
(US government works, public domain; credited in CREDITS.md), cover-cropped to 16:9, blurred, desaturated, pulled
toward their screen's colour and darkened, at the strengths approved on the concept page:

- orbit.jpg (Challenge): Cloudscape Over the Philippine Sea, Soft
- dusk.jpg (Gauntlet): Sunset from the ISS, Soft
- night.jpg (tournament bracket): ISS044-E-45215 Milky Way, Mid, brightened first (blur washes out single stars)

Soft: blur 5 px at 2048 wide, 20% screen colour, 15% darker. Mid: 12 px, 40%, 30% darker. Both 15% desaturated.
Run from the repo root: python3 tools/backdrops.py [download dir] (fetches the photos from Wikimedia Commons into it)."""
import os
import sys
import urllib.parse
import urllib.request

import numpy as np
from PIL import Image, ImageFilter, ImageOps

OUT = "crates/hst/assets/backdrops"
W, H = 1280, 720
SOFT = (5.0, 0.20, 0.15)
MID = (12.0, 0.40, 0.30)
# out file, Commons file name, strength, screen colour, brighten first, top of the crop (share of the photo's height:
# the night photo starts below the station's hardware, as on the concept page)
PHOTOS = [
    ("orbit.jpg", "Cloudscape_Over_the_Philippine_Sea.jpg", SOFT, (20, 40, 90), 1.0, None),
    ("dusk.jpg", "Sunset_from_the_ISS.JPG", SOFT, (150, 80, 45), 1.0, None),
    ("night.jpg", "ISS044-E-45215_Milky_Way.jpg", MID, (70, 40, 90), 1.25, 0.24),
]


def fetch(name, into):
    path = os.path.join(into, name)
    if not os.path.exists(path):
        url = "https://commons.wikimedia.org/wiki/Special:FilePath/" + urllib.parse.quote(name)
        req = urllib.request.Request(url, headers={"User-Agent": "opentennis-backdrops/1.0"})
        with urllib.request.urlopen(req) as r, open(path, "wb") as f:
            f.write(r.read())
    return path


def bake(src, strength, tint, gain, top):
    blur, share, dark = strength
    p = Image.open(src).convert("RGB")
    if top is not None:
        # the 16:9 strip from `top` down to the foot, centred across
        y = round(p.height * top)
        h = p.height - y
        w = round(h * W / H)
        x = (p.width - w) // 2
        p = p.crop((x, y, x + w, p.height))
    p = ImageOps.fit(p, (W, H), Image.LANCZOS)
    p = p.filter(ImageFilter.GaussianBlur(blur * W / 2048))
    a = np.asarray(p).astype(float) * gain
    a = np.clip(a, 0, 255)
    grey = a.mean(2, keepdims=True)
    a = a * 0.85 + grey * 0.15
    a = (a * (1 - share) + np.array(tint, float) * share) * (1 - dark)
    return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8))


def main():
    into = sys.argv[1] if len(sys.argv) > 1 else "context/backdrops"
    os.makedirs(into, exist_ok=True)
    os.makedirs(OUT, exist_ok=True)
    for out, name, strength, tint, gain, top in PHOTOS:
        img = bake(fetch(name, into), strength, tint, gain, top)
        img.save(os.path.join(OUT, out), quality=85, optimize=True, progressive=False)
        print(out, os.path.getsize(os.path.join(OUT, out)))


if __name__ == "__main__":
    main()
