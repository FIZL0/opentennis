#!/usr/bin/env python3
"""T160: for every word of the recorder's sample, when it changes relative to the live ball's update.
Usage: region_phase.py <slot> <frames>. Polls the whole match sample back to back; per frame takes the time of the
live ball's first change as 0 and prints, for words that change in most frames, how often and the median time
(ms, negative = before the ball) of their changes."""
import collections, os, statistics, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../tools"))
from pine import Pine
from rec import disc, match_regions
import pine
p = Pine(); d = disc(p)
p.load_state(int(sys.argv[1])); time.sleep(2)
gm, r = match_regions(p, d)
names, at = [], 0
for k, (a, n) in enumerate(r):
    names += [(k, o) for o in range(0, n, 4)]
ball0 = sum(n for _, n in r[:-2]) + 0x134     # the live ball's first-written word
when, frames, last, nread = collections.defaultdict(list), 0, p.read32(pine.VSYNC), []
for _ in range(int(sys.argv[2])):
    while (v := p.read32(pine.VSYNC)) == last: pass
    last, prev, ev, cnt = v, p.read_regions(r), [], 0
    while True:
        b = p.read_regions(r); t = time.monotonic(); cnt += 1
        if p.read32(pine.VSYNC) != v: break
        if b != prev: ev.append((t, [i for i in range(0, len(b), 4) if b[i:i+4] != prev[i:i+4]]))
        prev = b
    nread.append(cnt)
    t0 = next((t for t, ch in ev if ball0 in ch), None)
    if t0 is None: continue
    frames += 1
    for t, ch in ev:
        for i in ch: when[i].append((t - t0) * 1e3)
print("frames with a ball update", frames, "reads/frame median", statistics.median(nread))
rows = sorted((statistics.median(ts), i, len(ts)) for i, ts in when.items() if len(ts) > frames * 0.8)
for m, i, n in rows: print("%7.2f %4d region %d +%#x" % (m, n, *names[i // 4]))
