#!/usr/bin/env python3
"""T160: where the match's update falls against the frame clock's tick. Usage: update_phase.py <slot> <frames>.
Polls the frame clock, the match object's update counter (+0x50) and its update cursor (+0x18, at rest when it
points back at the match object's own list head +0x10) in one batch, and prints a histogram of when the counter
moves and when the cursor is away (ms after the tick), plus how often the counter moved 0, 1 or 2 times a frame."""
import collections, os, struct, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../tools"))
from pine import Pine
from rec import disc
p = Pine(); d = disc(p)
p.load_state(int(sys.argv[1])); time.sleep(2)
gm = p.read32(d["globals"])
ops = b"".join(struct.pack("<BI", 2, a) for a in (d["vsync"], gm + 0x50, gm + 0x18))
rd = lambda: struct.unpack("<III", p._call_raw(ops))
inc, busy, per = collections.Counter(), collections.Counter(), collections.Counter()
v0, c0, _ = rd(); t0 = time.monotonic(); n = 0; moved = 0
while n < int(sys.argv[2]):
    v, c, cur = rd(); t = time.monotonic()
    if v != v0: per[moved] += 1; moved = 0; v0, t0, n = v, t, n + 1
    ms = int((t - t0) * 1e3)
    if c != c0: inc[ms] += 1; moved += c - c0; c0 = c
    if cur != gm + 0x10: busy[ms] += 1
print("gm", hex(gm), "counter moves per frame", dict(per))
print("counter moved at ms:", dict(sorted(inc.items())))
print("cursor away at ms (polls):", dict(sorted(busy.items())))
