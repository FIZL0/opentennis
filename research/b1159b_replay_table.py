#!/usr/bin/env python3
"""B1159b: summarise b1159b_ace_replay_probe.py's log. Per point: the live point's hits (ball's along-court speed
flips sign or starts from rest), the tick it was decided (phase 3 -> 4); per replay: the first drawn tick (the first
tick from which the replay steps a tick a vsync or slower, after the skip's jumps), the ticks held more than one vsync,
and the camera shots. Usage: b1159b_replay_table.py <log>"""
import sys
pts = []; cur = None; rep = None
for l in open(sys.argv[1]):
    s = l.split()
    if s[0] == "done": break
    if s[1] == "forced": continue
    if s[1] == "replay":
        rep = []
        if pts: pts[-1]["rep"] = rep
        continue
    v, t, ph, cs, r, live, over = int(s[0]), int(s[1]), int(s[2]), s[3], int(s[4]), int(s[5]), int(s[6])
    z = float(s[9])
    if live or r:
        if rep is not None: rep.append((v, t, ph, cs))
        continue
    rep = None
    if ph == 2 and (cur is None or cur["end"] is not None):
        cur = {"live": [], "end": None, "over": False}; pts.append(cur)
    if cur is None: continue
    cur["live"].append((t, ph, z))
    if ph == 4 and cur["end"] is None: cur["end"] = t
    cur["over"] |= bool(over)

def hits(live):
    zs = {t: z for t, ph, z in live if ph in (2, 3)}
    ts = sorted(zs); out = []; pv = 0.0
    for a, b in zip(ts, ts[1:]):
        if b != a + 1: continue
        vz = zs[b] - zs[a]
        if abs(vz) > 0.08 and (abs(pv) < 0.02 or (vz > 0) != (pv > 0)):
            if not out or a - out[-1] > 8: out.append(a)
        pv = vz
    return out

for i, p in enumerate(pts):
    rows = p.get("rep")
    if not rows: continue
    h = hits(p["live"])
    # the replay starts over from the point's start: drop the post-point rows before the restart
    k = next((j for j in range(1, len(rows)) if rows[j][1] < rows[j - 1][1]), 0)
    rows = rows[k:]
    runs = []
    for v, t, ph, cs in rows:
        if runs and runs[-1][0] == t: runs[-1][1] += 1
        else: runs.append([t, 1, cs, ph])
    first = None
    for j in range(1, len(runs) - 4):
        if runs[j][0] > 2 and all(runs[k + 1][0] - runs[k][0] == 1 for k in range(j, j + 4)):
            first = runs[j][0]; break
    held = [f"{t}x{n}" for t, n, cs, ph in runs if n > 1 and first and t >= first - 1]
    cams = []
    for t, n, cs, ph in runs:
        if not cams or cams[-1][0] != cs: cams.append((cs, t))
    print(f"point {i + 1}: hits {h} decided {p['end']}  | replay first drawn {first}")
    print(f"   held {' '.join(held[:24])}{f' … ({len(held)} held)' if len(held) > 24 else ''}")
    print(f"   cams {' '.join(f'{c}@{t}' for c, t in cams)}")
