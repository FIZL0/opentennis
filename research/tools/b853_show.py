#!/usr/bin/env python3
"""B853: print a tools/record_npc.py walker recording (HST_GM=1) as one line per change: vsync, match phase, the
gallery's mark count/kind and run flag, the manager's tick counter, then per walker anim:frame:mode:counter."""
import struct, sys
d = open(sys.argv[1], "rb").read()
u = lambda o: struct.unpack_from("<I", d, o)[0]
f = lambda o: struct.unpack_from("<f", d, o)[0]
n = u(0)
G, MT, MGR, MGR2, J = 4, 4 + 0x180, 4 + 0x180 + 0x9d0, 4 + 0x180 + 0x9d0 + 0x280, 4 + 0x180 + 0x9d0 + 0x280 + 0x20
W = J + 8
GM = W + n * 0x380
size = GM + 0x360
last = None
for k, at in enumerate(range(4 + 4 * n, len(d) - size + 1, size)):
    s = lambda o: at + o
    v = u(s(0))
    phase = d[s(GM + 0x54)]
    count, kind = u(s(MGR + 0x248)), u(s(MGR + 0x244))
    run, tick = d[s(MGR2 + 1)], u(s(MGR2 + 0x14))
    ws = []
    for w in range(n):
        o = s(W + w * 0x380)
        ws.append(f"{u(o + 200)}:{f(o + 0x310 + 0x38):.0f}:{u(o + 0x210)}:{struct.unpack_from('<i', d, o + 0xd0)[0]}")
    key = (phase, count, kind, run, tuple(x.split(':')[0] + x.split(':')[2] + x.split(':')[3] for x in ws))
    if key != last or k % 60 == 0:
        print(k, v, "ph", phase, "marks", count, "kind", kind, "run", run, "tick", tick, " ".join(ws))
        last = key
