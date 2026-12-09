#!/usr/bin/env python3
"""B990: which replay cameras shrink the smash burst. Loads a save state and steps lock-step for <frames>, forcing an
instant replay after every point (as b984_rand_replay.py does). Prints a line whenever the camera mode byte, the
replay shot camera's shot number or the replay flag changes, and on every frame where the sound manager's MT19937
advances by 100 or more (a smash burst draws 120), with the ball's bounce count.

Usage: b990_replay_cam.py <slot> <frames> [noforce]
"""
import sys, time
sys.path.insert(0, "tools")
from pine import Pine

VSYNC, GM_PTR, CE_PTR = 0x1d5780, 0x422f80, 0x43b1d0
p = Pine(step=True)
p.load_state(int(sys.argv[1]))
time.sleep(2)
force = "noforce" not in sys.argv
last = p.next_frame(p.read32(VSYNC))
gm = p.read32(GM_PTR)
mt_at = p.read32(p.read32(CE_PTR) + 0x740)
prev_idx, prev = None, None
armed = force
for n in range(int(sys.argv[2])):
    v = last = p.next_frame(last)
    f = p.read32(gm + 0x344)
    if f & 0xff:
        armed = force
    if armed and f & 0xff0000 and not f & 0xff:
        p.write32(gm + 0x32c, p.read32(gm + 0x32c) & 0xff00ffff | 0x10000)
        p.write32(gm + 0x350, 1)
        p.write32(gm + 0x35c, p.read32(gm + 0x35c) & ~0xff | 1)
        armed = False
        print(v, "forced replay", flush=True)
    ch = p.read32(gm + 0xbc)
    cam = p.read32(ch + 0x64)
    mode, mode2 = p.read8(ch + 0x51), p.read8(ch + 0x52)
    shot, on = p.read8(cam + 0x114), p.read8(cam + 0x174)
    rep = p.read8(gm + 0x32e)
    idx = p.read32(mt_at + 0x9c4)
    ball = p.read32(gm + 0x88)
    b = p.read32(ball + 0x224) if ball else -1
    k = (mode, mode2, shot, on, rep, f & 0xff, f >> 16 & 0xff)
    if k != prev:
        print(v, "mode %#x mode2 %#x shot %#x on %d rep %d live %d over %d" % k, "bounces", b, flush=True)
        prev = k
    if prev_idx is not None and (idx - prev_idx) % 624 >= 100:
        print(v, "MT +%d" % ((idx - prev_idx) % 624), "bounces", b, "mode %#x shot %#x rep %d" % (mode, shot, rep), flush=True)
    prev_idx = idx
print("done")
