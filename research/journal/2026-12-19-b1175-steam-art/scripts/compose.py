"""B1175: tools/steam/grid.png and wide.png from two --no-hud frames and crates/hst/icon/logo.png.

compose.py GRID_FRAME WIDE_FRAME   (run from the repo root)
"""
import sys
from PIL import Image, ImageFilter

LOGO = Image.open("crates/hst/icon/logo.png").convert("RGBA")


def art(frame, crop, size, logo_w, logo_xy, out):
    im = Image.open(frame).convert("RGB").crop(crop).resize(size, Image.LANCZOS)
    logo = LOGO.resize((logo_w, round(LOGO.height * logo_w / LOGO.width)), Image.LANCZOS)
    at = Image.new("L", size)
    at.paste(logo.getchannel("A"), logo_xy)
    # the logo's own outline, blurred: a wide faint glow and a tight shadow, no panel and so no edge
    for blur, k in ((logo_w // 9, 0.55), (logo_w // 45, 0.75)):
        shade = at.filter(ImageFilter.GaussianBlur(blur)).point(lambda a: round(a * k))
        im.paste((4, 10, 20), mask=shade)
    im.paste(logo, logo_xy, logo)
    im.save(out, optimize=True)


grid, wide = sys.argv[1:]
art(grid, (182, 420, 822, 1380), (600, 900), 560, (20, 470), "tools/steam/grid.png")
art(wide, (0, 0, 1560, 729), (920, 430), 440, (16, 56), "tools/steam/wide.png")
