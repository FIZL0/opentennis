#!/usr/bin/env python3
"""B848: the original's point kinds in a bot-only match (save slot 5), watched without forcing anything: one line
each time the point kind, result kind, scoreboard state, the scoreboard's shot count, its two recorded shot branches
(latest, before) and their counter flags change. Usage (under tools/pcsx2.sh): b848_kinds.py OUTDIR [SECONDS]"""
import os, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../tools"))
from pine import Pine, VSYNC

RESULT, MATCH, SHOTS = 0x4230b8, 0x42d6c0, 0x3165f4
out = sys.argv[1]
os.makedirs(out, exist_ok=True)
secs = int(sys.argv[2]) if len(sys.argv) > 2 else 600
p = Pine()
p.load_state(5)
time.sleep(2)
m = p.read32(MATCH)
log = open(f"{out}/kinds.txt", "w")
t, last = time.time(), None
while time.time() - t < secs:
    row = (p.read32(m + 0x560), p.read32(RESULT), p.read8(m + 0x426), p.read32(SHOTS), p.read8(m + 0x1a0), p.read8(m + 0x1a1),
           p.read8(m + 0x1a2), p.read8(m + 0x1a3))
    if row != last:
        log.write(f"{time.time() - t:7.2f} vsync {p.read32(VSYNC)} kind {row[0]} result {row[1]} board {row[2]} shots {row[3]} "
                  f"branch {row[4]} {row[5]} counter {row[6]} {row[7]}\n")
        log.flush()
        last = row
    time.sleep(0.01)
