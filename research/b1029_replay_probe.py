#!/usr/bin/env python3
"""B1029/B1035: the original's game-own replays, forced on slot 5 at every point (when <when>: 'pause' = as the board's
pause runs out, as B996; 'end' = 3 ticks into the post-point). Logs every vsync: v tick phase cam rep live over
ball xyz | p0 xz | p1 xz | eye-block floats. Usage: orig.py <vsyncs> <out> <when> [shotdir shots_at_replay_N]"""
import sys, time, struct, os, subprocess
sys.path.insert(0, "tools")
from pine import Pine
VSYNC, GM = 0x1d5780, 0x422f80
p = Pine()
p.load_state(5); time.sleep(2)
out = open(sys.argv[2], "w"); when = sys.argv[3]
sd = sys.argv[4] if len(sys.argv) > 4 else None
lists = p.read_block(0x3fcc80, 0x60)
print("lists", lists.hex(), file=out)
print("windows", p.read_block(0x3fca6c, 0x38 * 9).hex(), file=out, flush=True)
fl = lambda b, o: struct.unpack_from("<f", b, o)[0]
last = p.read32(VSYNC); armed = True; prevph = None; post_t = None; reps = 0; was = False; prevcs = None
for _ in range(int(sys.argv[1])):
    v = last = p.next_frame(last)
    gm = p.read32(GM)
    if not gm: continue
    g = p.read_block(gm, 0x370)
    ph = g[0x55]; f = struct.unpack_from("<I", g, 0x344)[0]; tick = struct.unpack_from("<i", g, 0x36c)[0]; rep = g[0x32e]
    if f & 0xff: armed = True
    if ph == 4 and prevph != 4: post_t = tick
    fire = armed and not f & 0xff and ((when == "pause" and f & 0xff0000) or (when == "end" and ph == 4 and post_t is not None and tick >= post_t + 3))
    if fire:
        p.write32(gm + 0x32c, p.read32(gm + 0x32c) & 0xff00ffff | 0x10000)
        p.write32(gm + 0x350, 1)
        p.write32(gm + 0x35c, p.read32(gm + 0x35c) & ~0xff | 1)
        armed = False
        print(v, "forced", file=out, flush=True)
    prevph = ph
    ch = struct.unpack_from("<I", g, 0xbc)[0]; cs = p.read8(ch + 0x51)
    cam = p.read_block(p.read32(ch + 0x5c), 0xa8)
    ball = struct.unpack_from("<I", g, 0x88)[0]; b = p.read_block(ball + 0xe0, 12) if ball else bytes(12)
    pl = []
    for i in range(2):
        m = p.read_block(struct.unpack_from("<I", g, 0xa8 + 4 * i)[0] + 0x3d40 + 0x30, 12)
        pl.append(f"{fl(m,0):.2f},{fl(m,8):.2f}")
    on = bool(f & 0xff) or bool(rep)
    if on and not was: reps += 1
    was = on
    if sd and cs != prevcs and cs and str(reps) in sys.argv[5].split(","):
        subprocess.Popen(["tools/screenshot.sh", f"{sd}/r{reps}_v{v}_c{cs:x}.png"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    prevcs = cs
    cams = " ".join(f"{fl(cam, 0x60 + 4*j):.2f}" for j in range(16))
    print(v, tick, ph, hex(cs), rep, f & 0xff, f >> 16 & 0xff, " ".join(f"{fl(b,4*j):.2f}" for j in range(3)), "|", " ".join(pl), "|", cams, f"{fl(cam,0xa4):.3f}", file=out, flush=True)
print("done", reps, file=out, flush=True)
