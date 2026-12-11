#!/usr/bin/env python3
"""T160: per frame, the times (ms after the vsync tick) at which the live ball changed and which words changed.
Usage: frame_trace.py <slot> <frames> [skip]"""
import os, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../tools"))
from pine import Pine
from rec import disc, MATCH_BALL
import pine
p = Pine(); d = disc(p)
p.load_state(int(sys.argv[1])); time.sleep(2)
gm = p.read32(d["globals"]); r = [(p.read32(gm + 0x88), MATCH_BALL)]
last = p.read32(pine.VSYNC)
for k in range(int(sys.argv[2])):
    while (v := p.read32(pine.VSYNC)) == last: pass
    t0, last, prev, ev = time.monotonic(), v, p.read_regions(r), []
    while True:
        b = p.read_regions(r); t = time.monotonic()
        if p.read32(pine.VSYNC) != v: break
        if b != prev: ev.append("%.1f:%s" % ((t - t0) * 1e3, ",".join(hex(i)[2:] for i in range(0, len(b), 4) if b[i:i+4] != prev[i:i+4])[:40]))
        prev = b
    print(v, "%.1f" % ((time.monotonic() - t0) * 1e3), " ".join(ev), flush=True)
