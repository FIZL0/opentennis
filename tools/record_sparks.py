#!/usr/bin/env python3
"""Record the hit sparks (effects object +0xa8) every frame from a save-state load (bot games: slot 5).
Usage: record_sparks.py <slot> <frames> <out.bin>.

Sample: u32 vsync, effects object 0x100, sparks object 0x70, its 25 particles (0x40 each), its 25 random entries
(0x50 each: rotation 0x40, three uniforms), ball 0x290, court marker 8 (0x40)."""
import struct, sys, time
from pine import Pine
import rec
from quiet import Quiet

N = 25
p, want, out = Pine(step=True), int(sys.argv[2]), open(sys.argv[3], "wb")
d = rec.disc(p)  # any release: the effect manager's pointer sits 0x1000 past the globals
VSYNC, GM_PTR, FX_PTR = d["vsync"], d["globals"], d["globals"] + 0x1000
p.load_state(int(sys.argv[1]))
time.sleep(2)  # the load lands asynchronously; pointers read before it are stale
gm, fx = p.read32(GM_PTR), p.read32(FX_PTR)
sp = p.read32(fx + 0xa8)
r = [(fx, 0x100), (sp, 0x70), (p.read32(sp + 0x5c), N * 0x40), (p.read32(sp + 0x64), N * 0x50),
     (p.read32(gm + 0x88), 0x290), (p.read32(gm + 0xb8) + 0xd130 + 8 * 0x40, 0x40)]
Quiet(p, VSYNC, gm, out).run(want, lambda: p.read_regions(r))
