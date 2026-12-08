#!/usr/bin/env python3
"""B991: record an instant replay's first-bounce debris (grass blades, or clay clods) from the original.

Loads a save state (slot 5: doubles bot match on grass), forces the first point's instant replay once the point is
over (as tools/record_foot.py's FOOT_DEBRIS does) and, from the replay's start until <frames> samples, logs every frame.
With `dirt`, the court table's grass byte is cleared and its clay byte set, so the replay throws clods instead.

Usage: b991_replay_debris.py <slot> <frames> <out.bin> [dirt]

Header: u32 court. Sample (SIZE bytes): u32 vsync + 4 pad, ball 0x290, the sound manager's MT19937 0x9c8, the C
library's rand() state 8, the ball's first 3 contact records 0xf0 (zeros while it has none), the bounce debris
object's head 0x80, and its two pools (the one a first bounce fills, then the other): 30 bits of 0x90 each (alive +0,
matrix +0x10, speed +0x50, size +0x60, cell +0x64, spins +0x70), then the weather's wind 0x10.
"""
import os, struct, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools"))
from pine import Pine

VSYNC, GM_PTR, CE_PTR, COURT, RAND_PTR = 0x1d5780, 0x422f80, 0x43b1d0, 0x422f90, 0x1b80f0
p, want, out = Pine(), int(sys.argv[2]), open(sys.argv[3], "wb")
dirt = len(sys.argv) > 4 and sys.argv[4] == "dirt"
p.load_state(int(sys.argv[1]))
time.sleep(2)  # the load lands asynchronously; pointers read before it are stale
last = p.next_frame(p.read32(VSYNC))
gm, ce = p.read32(GM_PTR), p.read32(CE_PTR)
ball, bits, w = p.read32(gm + 0x88), p.read32(ce + 0x730), p.read32(gm + 0x84)
mt, rand_at = p.read32(ce + 0x740), p.read32(RAND_PTR) + 0xa8
pool, other = p.read32(bits + 0x60), p.read32(bits + 0x64)
print(f"debris object {bits:#x}, pools {pool:#x} {other:#x}", flush=True)
if dirt:  # the court's grass byte off, clay byte on
    ct = 0x415080 + 0x90 * p.read32(COURT)
    p.write32(ct, p.read32(ct) & 0xff0000ff | 0x10000)
out.write(struct.pack("<I", p.read32(COURT)))
n, armed, on = 0, True, False
while n < want:
    v = p.next_frame(last)
    if v != last + 1:
        print(f"missed frames {last + 1}..{v - 1}", flush=True)
    last = v
    f = p.read32(gm + 0x344)
    if armed and f & 0xff0000 and not f & 0xff:
        p.write32(gm + 0x32c, p.read32(gm + 0x32c) & 0xff00ffff | 0x10000)
        p.write32(gm + 0x350, 1)
        p.write32(gm + 0x35c, p.read32(gm + 0x35c) & ~0xff | 1)
        armed = False
        print(f"forced the replay at {v}", flush=True)
    on = on or (not armed and p.read32(gm + 0x32c) & 0xff00 != 0)
    if not on:
        continue
    c = p.read32(ball + 0x8f8)
    regions = [(ball, 0x290), (mt, 0x9c8), (rand_at, 8)] + ([(c, 0xf0)] if c else []) + [(bits, 0x80), (pool, 30 * 0x90), (other, 30 * 0x90), (w + 0x1a20, 0x10)]
    a = p.settle(regions, v)
    if a is None:
        print(f"missed frame {v} (it ticked mid-read)", flush=True)
        continue
    if not c:
        k = 0x290 + 0x9c8 + 8
        a = a[:k] + bytes(0xf0) + a[k:]
    out.write(struct.pack("<II", v, 0) + a)
    n += 1
print("done", n)
