#!/usr/bin/env python3
"""Record the ball-flight effects every frame from a save-state load (bot games: slot 5).
Usage: record_flight.py <slot> <frames> <out.bin>.

Sample: u32 vsync (padded to 8), effects object 0x100, flight ribbon (+0x9c) 0xb0, its 50 samples (0x10 each),
ball glow (+0xa4) 0x70, ball 0x290, court marker 8 (0x40)."""
import struct, sys, time
from pine import Pine
import rec
from quiet import Quiet

p, want, out = Pine(step=True), int(sys.argv[2]), open(sys.argv[3], "wb")
d = rec.disc(p)  # any release: the effect manager's pointer sits 0x1000 past the globals
VSYNC, GM_PTR, FX_PTR = d["vsync"], d["globals"], d["globals"] + 0x1000
p.load_state(int(sys.argv[1]))
time.sleep(2)  # the load lands asynchronously; pointers read before it are stale
gm, fx = p.read32(GM_PTR), p.read32(FX_PTR)
fl = p.read32(fx + 0x9c)
r = [(fx, 0x100), (fl, 0xb0), (p.read32(fl + 0x68), 50 * 0x10), (p.read32(fx + 0xa4), 0x70),
     (p.read32(gm + 0x88), 0x290), (p.read32(gm + 0xb8) + 0xd130 + 8 * 0x40, 0x40)]
assert p.read32(fl + 0x60) == 50, p.read32(fl + 0x60)
Quiet(p, VSYNC, gm, out, pad=8).run(want, lambda: p.read_regions(r))
