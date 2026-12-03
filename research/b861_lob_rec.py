#!/usr/bin/env python3
"""B861: who of a doubles team goes for a lob. Loads save slot <slot> and logs, for every frame it sees (PCSX2 may run
faster than 1x: frames it misses are skipped), one text line: vsync, match phase gm+0x55, rally shot count, last
hitter, the live ball's position, and per player its position (+0x3d70), contact branch (+0x3ec1), countdown
(+0x3ec4) and framed flag (+0x3f06). One PINE batch per frame. Usage: b861_lob_rec.py <slot> <seconds> [seed] > log; a seed overwrites one word of the AI generator's state after
the load, so the match plays out differently (a new sample of rallies).
Read by b861_lob_scan.py --text."""
import struct, sys, time
sys.path.insert(0, "tools")
from pine import Pine

VSYNC, GM_PTR, HITTER, SHOTS, AI_MT = 0x1d5780, 0x422f80, 0x423058, 0x423060, 0x427130
slot, secs = int(sys.argv[1]), float(sys.argv[2])
p = Pine()
p.load_state(slot)
time.sleep(2)  # the load lands asynchronously
if len(sys.argv) > 3:
    seed = int(sys.argv[3])
    p.write32(AI_MT + 4 * (1 + seed % 600), (seed * 2654435761) & 0xffffffff)
gm = p.read32(GM_PTR)
ball = p.read32(gm + 0x88)
players = [p.read32(gm + 0xa8 + 4 * i) for i in range(4)]
regions = [(gm + 0x50, 8), (HITTER, 16), (ball + 0xe0, 16)]
for a in players:
    regions += [(a + 0x3d70, 16), (a + 0x3ec0, 8), (a + 0x3f00, 8)]
end, last = time.monotonic() + secs, None
while time.monotonic() < end:
    v = p.read32(VSYNC)
    if v == last:
        continue
    if p.read32(GM_PTR) != gm:
        print("match over", flush=True)
        break
    b = p.read_regions(regions)
    if p.read32(VSYNC) != v:
        continue  # torn
    last = v
    ph = b[5]
    hitter, = struct.unpack_from("<i", b, 8)
    shots, = struct.unpack_from("<i", b, 16)
    bx, by, bz = struct.unpack_from("<3f", b, 24)
    out = [f"{v} {ph} {shots} {hitter} {bx:.3f} {by:.3f} {bz:.3f}"]
    o = 40
    for _ in players:
        x, y, z = struct.unpack_from("<3f", b, o)
        br, cd = b[o + 17], struct.unpack_from("<i", b, o + 20)[0]
        fr = b[o + 24 + 6]
        out.append(f"{x:.3f} {z:.3f} {br} {cd} {fr}")
        o += 32
    print(" ".join(out), flush=False)
print("done", flush=True)
