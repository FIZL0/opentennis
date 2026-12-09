#!/usr/bin/env python3
"""B989: rand() across instant replays forced on chosen points (B984 script, forcing the Nth point's replay).

Loads a save state (slot 5: doubles bot match on grass) and steps lock-step for <frames>, logging each frame's vsync,
the point flags word (gm+0x344: byte 0 point live, byte 2 point over) and the rand() state (the same reads as
tools/record_foot.py's FOOT_DEBRIS recipe). With `force`, the first point's replay is forced once the point is over
(as record_foot.py does), so the run's later rand() can be compared with a plain run's.

Usage: b989_rand_replay.py <slot> <frames> <out.tsv> [force=N,M,...] [mt_from]
force=2,3 forces the replay of the 2nd and 3rd points over (1-based).
With mt_from (a vsync), every frame from it also logs the sound manager's MT19937 (index and state, as
record_foot.py's extras read it) as a hex column.
"""
import sys, time
from pine import Pine

VSYNC, GM_PTR, RAND_PTR, CE_PTR = 0x1d5780, 0x422f80, 0x1b80f0, 0x43b1d0
p, want, out = Pine(step=True), int(sys.argv[2]), open(sys.argv[3], "w")
force = {int(x) for x in sys.argv[4].split("=")[1].split(",")} if len(sys.argv) > 4 and sys.argv[4].startswith("force=") else set()
over, was, go = 0, False, False
p.load_state(int(sys.argv[1]))
time.sleep(2)  # the load lands asynchronously; pointers read before it are stale
last = p.next_frame(p.read32(VSYNC))
gm = p.read32(GM_PTR)
rand_at = p.read32(RAND_PTR) + 0xa8
mt_from = int(sys.argv[5]) if len(sys.argv) > 5 else None
mt_at = p.read32(p.read32(CE_PTR) + 0x740)
n = 0
out.write("vsync\tflags\treplay\trand\n")
while n < want:
    v = p.next_frame(last)
    if v != last + 1:
        print(f"missed frames {last + 1}..{v - 1}", flush=True)
    last = v
    f = p.read32(gm + 0x344)
    now = bool(f & 0xff0000 and not f & 0xff)
    if now and not was and not (p.read32(gm + 0x32c) & 0xff0000):
        over += 1
        print(f"point over {over} at {v}", flush=True)
        if over in force:
            force.discard(over)
            go = True
    was = now
    if now and go:
        go = False
        p.write32(gm + 0x32c, p.read32(gm + 0x32c) & 0xff00ffff | 0x10000)
        p.write32(gm + 0x350, 1)
        p.write32(gm + 0x35c, p.read32(gm + 0x35c) & ~0xff | 1)
        print(f"forced the replay at {v}", flush=True)
    mt = mt_from is not None and v >= mt_from
    a = p.settle([(gm + 0x32c, 4), (rand_at, 8)] + ([(mt_at, 0x9c8)] if mt else []), v)
    if a is None:
        continue
    rep = a[0:4]
    r = int.from_bytes(a[8:16], "little")
    out.write(f"{v}\t{f:08x}\t{rep.hex()}\t{r:016x}" + (f"\t{a[16:16 + 0x9c8].hex()}" if mt else "") + "\n")
    n += 1
print("done", n)
