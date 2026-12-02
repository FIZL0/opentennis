#!/usr/bin/env python3
"""B853: save the court intro's first ticks to scratch slot 8, for tools/record_npc.py 8 <frames> <out> (HST_GM=1).
Usage (under tools/pcsx2.sh): b853_start.py [court steps]  → slot 2, ✕ ×4 (Ashley + the COMs' first picks), Start →
confirm screen (default court 5); with court steps: down, ✕ (Select Court), right × n, ✕, up; then ✕ starts the match.
Saves slot 8 on the intro's first ticks (the gallery manager's tick counter past 0), and prints the vsync, phase and court."""
import os, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../tools"))
from pine import Pine
from pick import vpad

p = Pine()
p.load_state(2); time.sleep(1.5)
vpad("sleep 2500", *["press cross 150", "sleep 1200"] * 4, "press start 150", "sleep 3000")
if sys.argv[1:]:
    n = int(sys.argv[1])  # 0 shows the default court (8 or 4, it alternates); from 8, 6 steps reach court 5
    vpad("press down 150", "sleep 600", "press cross 150", "sleep 1500", *["press right 150", "sleep 700"] * n,
         "press cross 150", "sleep 1500", "press up 150", "sleep 600")
old = p.read32(0x422f80)
vpad("press cross 150")
t = time.time()
while time.time() - t < 60:
    gm, m = p.read32(0x422f80), p.read32(0x43b1c0)
    if gm and gm != old and 0x100000 <= m < 0x2000000 and 1 <= p.read32(m + 0x1b74) < 100:
        p.save_state(8); time.sleep(2)
        print("saved 8 at vsync", p.read32(0x1d5780), "phase", p.read8(gm + 0x54), "court", p.read32(0x422f90))
        sys.exit()
    time.sleep(0.01)
sys.exit("match never started")
