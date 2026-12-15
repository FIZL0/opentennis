#!/usr/bin/env python3
"""B1057: the original's game-own replays, forced at every point as the board's pause runs out (as B996/B1029), logging
only camera changes: which shot each replay opens on, and whether an unmarked replay's first shot hands over to the one
numbered after it. Saves scratch state 8 once replay <save_after> has ended, and stops after <stop_unmarked> unmarked
replays (opened on 0x5b..0x60) have handed over. Usage: b1057_first_shot_probe.py <slot> <vsyncs> <out> <save_after>
<stop_unmarked>"""
import sys, time, struct
sys.path.insert(0, "tools")
from pine import Pine
VSYNC, GM = 0x1d5780, 0x422f80
slot, n, path, save_after, stop_unmarked = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
p = Pine()
p.load_state(slot); time.sleep(2)
out = open(path, "w")
last = p.read32(VSYNC); armed = True; reps = 0; was = False; prev = None; saved = False; unmarked = 0; opened_on = None
for _ in range(n):
    v = last = p.next_frame(last)
    gm = p.read32(GM)
    if not gm: continue
    g = p.read_block(gm, 0x370)
    ph = g[0x55]; f = struct.unpack_from("<I", g, 0x344)[0]; tick = struct.unpack_from("<i", g, 0x36c)[0]; rep = g[0x32e]
    if f & 0xff: armed = True
    if armed and not f & 0xff and f & 0xff0000:
        p.write32(gm + 0x32c, p.read32(gm + 0x32c) & 0xff00ffff | 0x10000)
        p.write32(gm + 0x350, 1)
        p.write32(gm + 0x35c, p.read32(gm + 0x35c) & ~0xff | 1)
        armed = False
        print(v, "forced", file=out, flush=True)
    ch = struct.unpack_from("<I", g, 0xbc)[0]; cs = p.read8(ch + 0x51)
    on = bool(f & 0xff) or bool(rep)
    if on and not was:
        reps += 1; opened_on = None
        print(v, "replay", reps, file=out, flush=True)
    if not on and was and reps >= save_after and not saved:
        p.save_state(8); saved = True
        print(v, "saved 8 after replay", reps, file=out, flush=True)
    was = on
    key = (cs, ph, f & 0xff)
    if key != prev:
        print(v, tick, ph, hex(cs), rep, f & 0xff, file=out, flush=True)
        if on and cs and opened_on is None:
            opened_on = cs
        if on and opened_on in range(0x5b, 0x61) and cs == opened_on + 1:
            unmarked += 1
            print(v, "unmarked", hex(opened_on), "->", hex(cs), file=out, flush=True)
            opened_on = -1
            if unmarked >= stop_unmarked:
                break
    prev = key
print("done", reps, file=out, flush=True)
