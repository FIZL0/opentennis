#!/usr/bin/env python3
"""B853: court 5's creature crowd through the court intro. Loads scratch slot 8 (research/tools/b853_start.py on
court 5), finds the crowd objects by vtable in the state's RAM and prints, every few ticks, the gallery manager's tick
counter and each creature's on flag, UV frame and level (as research/journal/2026-10-07-p14-npc/scripts/p14d_dump.py
reads them)."""
import os, struct, sys, time, zipfile
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../tools"))
from pine import Pine, state_file
ram = zipfile.ZipFile(state_file(8)).read("eeMemory.bin")
objs = [a for a in range(0x100000, len(ram), 4) if struct.unpack_from("<I", ram, a)[0] == 0x1d1d80]
p = Pine(); p.load_state(8); time.sleep(0.3)
last = None
t = time.time()
while time.time() - t < 9:
    m = p.read32(0x43b1c0)
    tick = p.read32(m + 0x1b74)
    if tick == last: continue
    last = tick
    row = []
    for o in objs:
        b = p.read_block(o + 0xa4, 0x10)
        row.append(struct.unpack_from("<iBiiB", b))
    print(tick, p.read8(p.read32(0x422f80) + 0x54), " ".join(f"{r[1]}/{r[2]}/{r[3]}" for r in row))
