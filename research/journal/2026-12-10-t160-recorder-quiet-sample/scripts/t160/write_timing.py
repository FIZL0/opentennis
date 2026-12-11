#!/usr/bin/env python3
"""T160: when, within a frame, does the running game write the live ball? Usage: write_timing.py <slot> <frames>.
Loads the state, then for each frame polls the live ball (and the match object) back to back from the vsync tick
to the next one, and prints a histogram of the times (ms after the tick) at which a read differed from the one
before, plus how long frames last."""
import collections, os, struct, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../tools"))
from pine import Pine
from rec import disc, MATCH_BALL

p = Pine(); d = disc(p)
import pine
p.load_state(int(sys.argv[1])); time.sleep(2)
gm = p.read32(d["globals"])
r = [(p.read32(gm + 0x88), MATCH_BALL)]; print("gm %x ball %x" % (gm, r[0][0]), flush=True)
hist, lens, fields, last = collections.Counter(), [], collections.Counter(), p.read32(pine.VSYNC)
for _ in range(int(sys.argv[2])):
    while (v := p.read32(pine.VSYNC)) == last: pass
    t0, last, prev = time.monotonic(), v, p.read_regions(r)
    while True:
        b = p.read_regions(r); t = time.monotonic()
        if p.read32(pine.VSYNC) != v: break
        if b != prev:
            hist[int((t - t0) * 2000) / 2] += 1
            fields[tuple(i for i in range(0, len(b), 4) if b[i:i+4] != prev[i:i+4])[:6]] += 1
        prev = b
    lens.append(time.monotonic() - t0)
print("frame ms: min %.2f max %.2f" % (min(lens) * 1e3, max(lens) * 1e3))
print("changes by ms after tick (0.5 ms bins):")
for k in sorted(hist): print(f"  {k:5.1f} {hist[k]}")
print("changed word offsets (first 6):")
for k, n in fields.most_common(12): print(" ", n, [hex(x) for x in k])
