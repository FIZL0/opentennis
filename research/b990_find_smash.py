#!/usr/bin/env python3
"""B990: look for smash bursts, live and in forced instant replays. Loads <slot>, steps lock-step for <frames>
forcing a replay after every point (as b984_rand_replay.py does), and prints each frame where the alive count of the
four 30-entry effect pools changes (found in EE RAM by their header: 0x1101, stride 0x90, count 30), with the camera
mode byte (the replay shot number), the replay flag and the first entry's size. Saves scratch state 9 at the end so a
next run can carry on from it.

Usage: b990_find_smash.py <slot> <frames>
"""
import struct, sys, time
sys.path.insert(0, "tools")
from pine import Pine

VSYNC, GM_PTR = 0x1d5780, 0x422f80
p = Pine(step=True)
p.load_state(int(sys.argv[1]))
time.sleep(2)
last = p.next_frame(p.read32(VSYNC))
gm = p.read32(GM_PTR)
ram = b"".join(p.read_block(a, 0x8000) for a in range(0x1000000, 0x2000000, 0x8000))
sig, pools, i = struct.pack("<III", 0x1101, 0x90, 0x1e), [], 0
while (i := ram.find(sig, i + 1)) >= 0:
    pools.append(0x1000000 + i - 0xc)
print("pools", [hex(a) for a in pools], flush=True)
L = 0x20 + 30 * 0x90
armed, prev = True, None
for n in range(int(sys.argv[2])):
    v = last = p.next_frame(last)
    f = p.read32(gm + 0x344)
    if f & 0xff:
        armed = True
    if armed and f & 0xff0000 and not f & 0xff:
        p.write32(gm + 0x32c, p.read32(gm + 0x32c) & 0xff00ffff | 0x10000)
        p.write32(gm + 0x350, 1)
        p.write32(gm + 0x35c, p.read32(gm + 0x35c) & ~0xff | 1)
        armed = False
        print(v, "forced replay", flush=True)
    b = p.read_regions([(a, L) for a in pools])
    al = tuple(sum(b[j * L + 0x20 + k * 0x90] != 0 for k in range(30)) for j in range(len(pools)))
    if al != prev:
        ch = p.read32(gm + 0xbc)
        s = ["%.4f" % struct.unpack_from("<f", b, j * L + 0x20 + 0x60)[0] for j in range(len(pools))]
        print(v, "mode %#x rep %d" % (p.read8(ch + 0x51), p.read8(gm + 0x32e)), "alive", al, "size0", s, flush=True)
        prev = al
p.save_state(9)
time.sleep(3)
print("saved 9 near", p.read32(VSYNC))
