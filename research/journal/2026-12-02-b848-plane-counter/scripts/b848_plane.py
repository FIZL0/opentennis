#!/usr/bin/env python3
"""B848 (from B847's b847_plane.py; `watch four`: the point kind is held at 4, a counter, while the scoreboard is up): logs court 2's plane (trigger type 6) in the original, watched without
forcing its conditions, with its z on every sample while it is on (z falls 3.9857666 a tick from its start, so z
counts the ticks it flew).
`setup`: from save slot 2 (main menu) starts a singles match on court 2 (b261_plane.py's menu path) and saves the
first serve to scratch slot 9. `watch [zero]`: from slot 9, P1 serves and then stands; logs each point's result
kind, point kind and whether the plane is on (and its z). With `zero` the point kind is held at 0 while the
scoreboard is up, to see whether the plane needs it. Each log line carries the wall clock, to line it up with
a recording of PCSX2's sound output (pw-record).
Usage (under tools/pcsx2.sh): b836_plane.py OUTDIR setup|watch [zero] [POINTS]"""
import os, struct, subprocess, sys, time, zipfile
T = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../tools")
sys.path.insert(0, T)
from pine import Pine, VSYNC
from pick import vpad

COURT, GAME, RESULT, MATCH = 0x422f90, 0x422f80, 0x4230b8, 0x42d6c0
out = sys.argv[1]
os.makedirs(out, exist_ok=True)
p = Pine()
f32 = lambda a: struct.unpack("<f", struct.pack("<I", p.read32(a)))[0]


def at_serve():
    gm = p.read32(GAME)
    pl = gm and p.read32(gm + 0xa8)
    return pl and p.read8(gm + 0x55) == 2 and p.read8(pl + 0x3fa4) == 1


if sys.argv[2] == "setup":
    p.load_state(2)
    time.sleep(2)
    vpad("sleep 1500", "press triangle 150", "sleep 1500", "press cross 150", "sleep 2500", "press left 150", "sleep 800", "press cross 150", "sleep 2500",
         "press cross 150", "sleep 1500", "press cross 150", "sleep 2500", "press cross 150", "sleep 1500",
         "press cross 150", "sleep 1500")
    p.write32(COURT, 2)
    vpad("press start 150")
    for _ in range(80):
        p.write32(COURT, 2)
        time.sleep(0.1)
    t = time.time()
    while not at_serve() and time.time() - t < 120:
        time.sleep(0.2)
    print("court", p.read32(COURT), "serve", at_serve(), flush=True)
    p.save_state(9)
    time.sleep(3)
    sys.exit()

if sys.argv[2] == "ticks":
    # one line a vsync from slot 9 through POINTS points: vsync, phase (gm+0x55), its tick count (gm+0x58: it stands
    # still in the game's loading stalls), point kind, plane on, its z as a float and its bits
    points = int(sys.argv[3]) if len(sys.argv) > 3 else 4
    home = subprocess.run(["agent-runner", "home", "slots"], capture_output=True, text=True, cwd=T).stdout.strip()
    states = f"{home}/pcsx2/s{os.environ.get('HST_PCSX2', '4')}/PCSX2/sstates/SCUS-97610 (72326E67).09.p2s"
    ram = zipfile.ZipFile(states).read("eeMemory.bin")
    plane = [a for a in range(0x100000, len(ram), 4) if struct.unpack_from("<I", ram, a)[0] == 0x1d2180 and ram[a + 0x50] == 6][0]
    p.load_state(9)
    time.sleep(2)
    m = p.read32(MATCH)
    log = open(f"{out}/ticks.txt", "w")
    for k in range(points):
        vpad("press cross 150", "sleep 700", "press cross 150", "sleep 700", "press cross 150")
        t, v = time.time(), 0
        while time.time() - t < 16:
            v = p.next_frame(v)
            gm = p.read32(GAME)
            z = p.read32(plane + 0x1e0 + 8)
            log.write(f"{k} {v} phase {p.read8(gm + 0x55)} tick {p.read32(gm + 0x58)} kind {p.read32(m + 0x560)} plane {p.read8(plane + 0x281)} "
                      f"z {struct.unpack('<f', struct.pack('<I', z))[0]:.4f} {z:08x}\n")
        log.flush()
        print("point", k, flush=True)
    sys.exit()
zero = "zero" in sys.argv
four = "four" in sys.argv
points = int(sys.argv[-1]) if sys.argv[-1].isdigit() else 12
home = subprocess.run(["agent-runner", "home", "slots"], capture_output=True, text=True, cwd=T).stdout.strip()
states = f"{home}/pcsx2/s{os.environ.get('HST_PCSX2', '4')}/PCSX2/sstates/SCUS-97610 (72326E67).09.p2s"
ram = zipfile.ZipFile(states).read("eeMemory.bin")
objs = [a for a in range(0x100000, len(ram), 4) if struct.unpack_from("<I", ram, a)[0] == 0x1d2180 and ram[a + 0x50] == 6]
print("plane objects", [hex(a) for a in objs], flush=True)
plane = objs[0]
p.load_state(9)
time.sleep(2)
m = p.read32(MATCH)
log = open(f"{out}/watch{'_zero' if zero else '_four' if four else ''}.txt", "w")
flown = 0
for k in range(points):
    vpad("press cross 150", "sleep 700", "press cross 150", "sleep 700", "press cross 150")
    t, last, seen = time.time(), None, False
    while time.time() - t < 16:
        if (zero or four) and p.read8(m + 0x426) == 0:
            p.write32(m + 0x560, 4 if four else 0)
        on = p.read8(plane + 0x281)
        gm = p.read32(GAME)
        row = (p.read32(RESULT), p.read32(m + 0x560), p.read8(m + 0x426), on, gm and p.read8(gm + 0x55))
        if row != last or on:
            log.write(f"{k} {time.time():.2f} {time.time() - t:.2f} vsync {p.read32(VSYNC)} state {row[4]} result {row[0]} kind {row[1]} board {row[2]} plane {on} z {f32(plane + 0x1e0 + 8):.1f}\n")
            log.flush()
            last = row
        seen |= bool(on)
        if not on:  # polled flat out while it flies, so its last z before the reset is seen
            time.sleep(0.03)
    flown += seen
    print("point", k, "result", last[0], "kind", last[1], "plane", seen, flush=True)
print("flown", flown, flush=True)
