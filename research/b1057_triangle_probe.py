#!/usr/bin/env python3
"""B1057: does △ (Change Camera) during an asked replay carry its tracking shot over to later replays? From a human slot
(3/4): P1 mashes cross through serve and rally (vpad); in each point's post-point, once the board has paused, square asks
for a replay; during the first <presses> asked replays' rally, triangle starts it over once. Logs camera changes only:
v tick phase cam rep live. Usage: b1057_triangle_probe.py <slot> <vsyncs> <out> <presses>"""
import sys, time, struct
sys.path.insert(0, "tools")
from pine import Pine
import vpad
VSYNC, GM = 0x1d5780, 0x422f80
slot, n, path, presses = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], int(sys.argv[4])
p = Pine()
p.load_state(slot); time.sleep(1)
out = open(path, "w")
last = p.read32(VSYNC); k = 0; asked_pt = False; prevph = None; prev = None; replays = 0; was = False; pressed = False
for _ in range(n):
    v = last = p.next_frame(last)
    gm = p.read32(GM)
    if not gm: continue
    g = p.read_block(gm, 0x370)
    ph = g[0x55]; f = struct.unpack_from("<I", g, 0x344)[0]; tick = struct.unpack_from("<i", g, 0x36c)[0]; rep = g[0x32e]
    r40 = struct.unpack_from("<I", g, 0x360)[0]
    live = f & 0xff
    if ph == 2 and prevph != 2 and not live: asked_pt = False
    if live and not was:
        replays += 1; pressed = False
        print(v, "replay", replays, file=out, flush=True)
    was = bool(live)
    if not live and ph in (2, 3) and k % 15 == 0: vpad.send(['press cross 150'])
    if not live and ph == 4 and r40 and not asked_pt and k % 10 == 0:
        vpad.send(['press square 200']); asked_pt = True; print(v, "asked", file=out, flush=True)
    if live and ph == 3 and not pressed and replays <= presses and k % 10 == 0:
        ch = struct.unpack_from("<I", g, 0xbc)[0]
        if p.read8(ch + 0x51) == 6:
            vpad.send(['press triangle 200']); pressed = True; print(v, "triangle", file=out, flush=True)
    prevph = ph; k += 1
    ch = struct.unpack_from("<I", g, 0xbc)[0]; cs = p.read8(ch + 0x51)
    key = (cs, ph, live)
    if key != prev:
        print(v, tick, ph, hex(cs), rep, live, file=out, flush=True)
    prev = key
print("done", file=out, flush=True)
