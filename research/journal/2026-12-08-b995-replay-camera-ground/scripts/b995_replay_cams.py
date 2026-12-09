#!/usr/bin/env python3
"""B995: the original's replay cameras over many replays. From save slot <slot>, steps lock-step for <frames>,
forcing an instant replay after every point (as research/b990_replay_cam.py does), and writes one sample per vsync
while a replay runs (the B172 layout plus the flags): u32 vsync, u8 shot on (handler+0x51), u8 shot number
(*(handler+0x64)+0x114), u8 replay byte (gm+0x32e), u8 gm+0x344 low byte, u8 its third byte, the frame table
(0x79 x 0x40), the camera eye/look/up/fov (0x40). B1000: [every] forces the replay on every <every>th point only
(0 = never: natural replays only), and samples are written too while a post-point cut-away is on (handler+0x51 set).
Usage: b995_replay_cams.py <slot> <frames> <out.bin> [every]"""
import sys, time, struct
sys.path.insert(0, "tools")
from pine import Pine

VSYNC, GM_PTR = 0x1d5780, 0x422f80
p = Pine(step=True)
p.load_state(int(sys.argv[1]))
time.sleep(2)
out = open(sys.argv[3], "wb")
last = p.next_frame(p.read32(VSYNC))
armed, n, reps, was = True, 0, 0, False
every = int(sys.argv[4]) if len(sys.argv) > 4 else 1
points, over = 0, False
for _ in range(int(sys.argv[2])):
    v = last = p.next_frame(last)
    gm = p.read32(GM_PTR)
    if not gm:
        continue
    f = p.read32(gm + 0x344)
    if f & 0xff:
        armed = True
    if f & 0xff0000 and not over:
        points += 1
        print(v, "point", points, flush=True)
    over = bool(f & 0xff0000)
    if armed and f & 0xff0000 and not f & 0xff and every and points % every == 0:
        p.write32(gm + 0x32c, p.read32(gm + 0x32c) & 0xff00ffff | 0x10000)
        p.write32(gm + 0x350, 1)
        p.write32(gm + 0x35c, p.read32(gm + 0x35c) & ~0xff | 1)
        armed = False
        print(v, "forced replay", flush=True)
    rep = p.read8(gm + 0x32e)
    on = bool(f & 0xff) or bool(rep)
    if on and not was:
        reps += 1
        print(v, "replay", reps, flush=True)
    was = on
    ch, sc = p.read32(gm + 0xbc), p.read32(gm + 0xb8)
    if not on and not p.read8(ch + 0x51):
        continue
    cam = p.read32(ch + 0x64)
    num = p.read8(cam + 0x114) if cam else 0xff
    out.write(struct.pack("<IBBBBB", v, p.read8(ch + 0x51), num, rep, f & 0xff, f >> 16 & 0xff)
              + p.read_block(sc + 0xd130, 0x79 * 0x40) + p.read_block(0x1e7d20, 0x40))
    n += 1
print("done", n, "samples", reps, "replays", flush=True)
