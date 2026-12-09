#!/usr/bin/env python3
"""B1029: the original's replays from a human slot (3/4): P1 mashes cross through serve and rally (vpad); in each
point's post-point, once the board has paused, 'ask' presses square (an asked replay), 'force' forces the game's own.
Logs every vsync like orig.py. Usage: orig2.py <slot> <vsyncs> <out> ask|force"""
import sys, time, struct
sys.path.insert(0, "tools")
from pine import Pine
import vpad
VSYNC, GM = 0x1d5780, 0x422f80
p = Pine()
p.load_state(int(sys.argv[1])); time.sleep(1)
out = open(sys.argv[3], "w"); mode = sys.argv[4]
fl = lambda b, o: struct.unpack_from("<f", b, o)[0]
last = p.read32(VSYNC); n = 0; asked_pt = False; armed = True; prevph = None
for _ in range(int(sys.argv[2])):
    v = last = p.next_frame(last)
    gm = p.read32(GM)
    if not gm: continue
    g = p.read_block(gm, 0x370)
    ph = g[0x55]; f = struct.unpack_from("<I", g, 0x344)[0]; tick = struct.unpack_from("<i", g, 0x36c)[0]; rep = g[0x32e]
    r40 = struct.unpack_from("<I", g, 0x360)[0]
    live = f & 0xff
    if ph == 2 and prevph != 2 and not live: asked_pt = False
    if f & 0xff: armed = True
    if not live and ph in (2, 3) and n % 15 == 0: vpad.send(['press cross 150'])
    if mode == "ask" and not live and ph == 4 and r40 and not asked_pt and n % 10 == 0:
        vpad.send(['press square 200']); asked_pt = True; print(v, "asked", file=out, flush=True)
    if mode == "force" and armed and not live and f & 0xff0000:
        p.write32(gm + 0x32c, p.read32(gm + 0x32c) & 0xff00ffff | 0x10000)
        p.write32(gm + 0x350, 1)
        p.write32(gm + 0x35c, p.read32(gm + 0x35c) & ~0xff | 1)
        armed = False; print(v, "forced", file=out, flush=True)
    prevph = ph; n += 1
    ch = struct.unpack_from("<I", g, 0xbc)[0]; cs = p.read8(ch + 0x51)
    cam = p.read_block(p.read32(ch + 0x5c), 0xa8)
    ball = struct.unpack_from("<I", g, 0x88)[0]; b = p.read_block(ball + 0xe0, 12) if ball else bytes(12)
    pl = []
    for i in range(2):
        m = p.read_block(struct.unpack_from("<I", g, 0xa8 + 4 * i)[0] + 0x3d40 + 0x30, 12)
        pl.append(f"{fl(m,0):.2f},{fl(m,8):.2f}")
    cams = " ".join(f"{fl(cam, 0x60 + 4*j):.2f}" for j in range(16))
    print(v, tick, ph, hex(cs), rep, live, f >> 16 & 0xff, " ".join(f"{fl(b,4*j):.2f}" for j in range(3)), "|", " ".join(pl), "|", cams, f"{fl(cam,0xa4):.3f}", file=out, flush=True)
print("done", file=out, flush=True)
