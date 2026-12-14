#!/usr/bin/env python3
"""B1159b: where the original's game-own replays start and which ticks they slow, for aces too. Loads <slot> (3: P1
human), forces a game-own replay at every point as the board's pause runs out (as B996/B1029), and logs every vsync:
v tick phase cam rep live over ball-xyz. P1 only serves (✕ when the serve wait drags on) and never moves, so the
CPUs' serves at P1 go by as aces. Usage: b1159b_ace_replay_probe.py <slot> <vsyncs> <out>"""
import sys, time, struct, subprocess
sys.path.insert(0, "tools")
from pine import Pine
VSYNC, GM = 0x1d5780, 0x422f80
slot, n, path = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
p = Pine()
p.load_state(slot); time.sleep(2)
out = open(path, "w")
fl = lambda b, o: struct.unpack_from("<f", b, o)[0]
last = p.read32(VSYNC); armed = True; wait = 0; reps = 0; was = False
for _ in range(n):
    v = last = p.next_frame(last)
    gm = p.read32(GM)
    if not gm: continue
    g = p.read_block(gm, 0x370)
    ph = g[0x55]; f = struct.unpack_from("<I", g, 0x344)[0]; tick = struct.unpack_from("<i", g, 0x36c)[0]; rep = g[0x32e]
    if f & 0xff: armed = True
    if armed and not f & 0xff and f & 0xff0000:
        p.write32(gm + 0x32c, p.read32(gm + 0x32c) & 0xff00ffff | 0x10000)
        p.write32(gm + 0x350, 1)
        p.write32(gm + 0x35c, p.read32(gm + 0x35c) & ~0xff | 1)
        armed = False
        print(v, "forced", file=out, flush=True)
    on = bool(f & 0xff) or bool(rep)
    if on and not was:
        reps += 1; print(v, "replay", reps, file=out, flush=True)
    was = on
    # the serve wait: P1's own serve waits for ✕ (a CPU's starts by itself)
    wait = wait + 1 if ph == 2 and not on else 0
    if wait > 120 and wait % 50 == 0:
        subprocess.run(["tools/vpad.py", "send", "press cross 150"])
    ball = struct.unpack_from("<I", g, 0x88)[0]; b = p.read_block(ball + 0xe0, 12) if ball else bytes(12)
    ch = struct.unpack_from("<I", g, 0xbc)[0]; cs = p.read8(ch + 0x51)
    print(v, tick, ph, hex(cs), rep, f & 0xff, f >> 16 & 0xff, " ".join(f"{fl(b, 4 * j):.3f}" for j in range(3)),
          file=out, flush=True)
print("done", reps, file=out, flush=True)
