#!/usr/bin/env python3
"""Record the landing markers' models every frame from a save-state load (any release: tools/rec.py DISCS). The marker
object is the match manager's +0xa4; its two effect models sit at +0x1a8 (the red landing marker, checked against
its disc model) and +0x134 (never played in a bot match: the yellow smash marker's, presumably). Usage: record_marker.py <slot> <frames> <out.bin>.
Header: per model u32 MOR entry count.
Sample: u32 vsync, the marker object 0x200, then per model: model 0x80, MOR player 0x30, MTA player 0x30, MOR entries (0x28 each).
MARKER_HUMANS=0,2 writes character MARKER_CHAR (default 0) into those players' entries of the marker object's
receiver list (+0x190, -1 for a CPU) every frame, so the smash-point search runs for them in a bot match;
MARKER_LOBS=1,3 forces those players' strokes to lobs (research/smash_mark_rec.py): the yellow smash marker shows."""
import os, struct, sys, time
from pine import Pine
from quiet import Quiet
import rec

p, want, out = Pine(step=True), int(sys.argv[2]), open(sys.argv[3], "wb")
d = rec.disc(p)
p.load_state(int(sys.argv[1]))
time.sleep(2)  # the load lands asynchronously; pointers read before it are stale
gm = p.read32(d["globals"])
mo = p.read32(gm + 0xa4)
r, head = [(mo, 0x200)], []
for off in (0x134, 0x1a8):
    m = p.read32(mo + off)
    mor, mta = p.read32(p.read32(m) + 0xc), p.read32(p.read32(m + 12) + 0xc)
    nm = p.read32(mor + 8)
    r += [(m, 0x80), (mor, 0x30), (mta, 0x30)] + [(p.read32(p.read32(mor + 0xc) + 4 * i), 0x28) for i in range(nm)]
    head.append(nm)
out.write(struct.pack("<2I", *head))
ids = lambda v: [int(k) for k in os.environ.get(v, "").split(",") if k]
HUMANS, LOBS, CHAR = ids("MARKER_HUMANS"), ids("MARKER_LOBS"), int(os.environ.get("MARKER_CHAR", "0"))
pl = [p.read32(gm + 0xa8 + 4 * k) for k in range(4)]


def grab():
    for k in HUMANS:
        if p.read32(mo + 0x190 + 4 * k) != CHAR:
            p.write32(mo + 0x190 + 4 * k, CHAR)
    for k in LOBS:
        if p.read32(pl[k] + 0x3ec4) < 0x80000000 and p.read32(pl[k] + 0x3ee4) != 4:
            p.write32(pl[k] + 0x3ee4, 4)
    return p.read_regions(r)


Quiet(p, d["vsync"], gm, out).run(want, grab)
