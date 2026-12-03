#!/usr/bin/env python3
"""B861: in a recorded doubles match (record_p2m2.py layout), every rally ball that flies high (a lob: apex over
<min apex> m) toward a team: per frame both teammates' position, contact branch and countdown; then a summary line
(who moved toward the ball's landing, who pressed). Usage: b861_lob_scan.py <match.bin | b861_lob_rec.py log>
[min apex m] [verbose]. A log's frames may skip vsyncs; a framed hit (death lob) is marked. B861a: per teammate the
contact vsync it first locked on to (vsync + countdown, - if never); TIE when both locked on to the same one."""
import struct, sys
SAMPLE = 4 + 0x90 + 0x180 + 0x100 + 0x290 + 4 * (0x200 + 0x400) + 0x290 + 0x50
GLOB, GM = 4 + 0x90, 4 + 0x90 + 0x180
BALL = GM + 0x100  # gm+0x98's
PL = BALL + 0x290
LIVE = PL + 4 * 0x600  # *(gm+0x88): the live ball
text = not sys.argv[1].endswith(".bin")
d = open(sys.argv[1], "rb").read()
if text:
    rows = []
    for l in d.decode().splitlines():
        f = l.split()
        if len(f) != 27: continue
        ps = [((float(f[7 + 5 * j]), 0.0, float(f[8 + 5 * j])), int(f[9 + 5 * j]), int(f[10 + 5 * j]), int(f[11 + 5 * j])) for j in range(4)]
        rows.append((int(f[2]), int(f[3]), (float(f[4]), float(f[5]), float(f[6])), ps, int(f[1]), int(f[0])))
apex_min = float(sys.argv[2]) if len(sys.argv) > 2 else 4.0
verbose = len(sys.argv) > 3
n = len(rows) if text else len(d) // SAMPLE
i32 = lambda b, o: struct.unpack_from("<i", b, o)[0]
def frame(k):
    if text: return rows[k]
    s = d[k * SAMPLE:(k + 1) * SAMPLE]
    shots, hitter = i32(s, GLOB + 0xe0), i32(s, GLOB + 0xd8)
    ball = struct.unpack_from("<3f", s, LIVE + 0xe0)
    ps = []
    for j in range(4):
        b = s[PL + j * 0x600 + 0x200:PL + (j + 1) * 0x600]
        pos = struct.unpack_from("<3f", b, 0x170)
        ps.append((pos, b[0x2c1], i32(b, 0x2c4), 0))
    return shots, hitter, ball, ps, s[GM + 0x55], i32(s, 0)
k, cnt, both_move, both_press, both_near, both_lock, ties, deaths = 0, 0, 0, 0, 0, 0, 0, 0
while k < n - 1:
    shots, hitter, *_ = frame(k)
    if hitter < 0:
        k += 1; continue
    end = k
    while end < n and frame(end)[0] == shots and frame(end)[4] == 3:
        end += 1
    seg = [frame(j) for j in range(k, end)]
    if len(seg) > 10 and min(f[2][1] for f in seg) < -apex_min:
        team = (hitter & 1) ^ 1
        cnt += 1
        land = seg[-1][2]
        moved, pressed, near = [], [], []
        for t in (team, team + 2):
            p0, p1 = seg[0][3][t][0], seg[-1][3][t][0]
            d0 = ((p0[0] - land[0]) ** 2 + (p0[2] - land[2]) ** 2) ** .5
            d1 = ((p1[0] - land[0]) ** 2 + (p1[2] - land[2]) ** 2) ** .5
            moved.append(round(d0 - d1, 2))
            pressed.append(any(f[3][t][2] >= 0 or f[3][t][2] == -3 for f in seg))
            near.append(round(d1, 1))
        both_move += all(m > 1.0 for m in moved)
        locked = any(f[3][team][2] > 0 and f[3][team + 2][2] > 0 for f in seg)
        both_near += all(m < 2.5 for m in near)
        both_lock += locked
        both_press += all(pressed)
        framed = any(f[3][hitter][3] for f in seg[:3])
        deaths += framed
        contact = [next((f[5] + f[3][t][2] for f in seg if f[3][t][2] >= 0), None) for t in (team, team + 2)]
        tie = None not in contact and contact[0] == contact[1]
        ties += tie
        print(f"frame {k}..{end} {'DEATH ' if framed else ''}shot {shots} by P{hitter} apex {-min(f[2][1] for f in seg):.1f} ball end {land[0]:.1f},{land[2]:.1f}"
              f" closer by {moved} ends {near} m off pressed {pressed} contact {['-' if c is None else c for c in contact]}"
              f"{' BOTH LOCKED' if locked else ''}{' TIE' if tie else ''}")
        if verbose:
            for j, f in enumerate(seg):
                print("  ", k + j, " ".join(f"P{t}[{f[3][t][0][0]:.2f},{f[3][t][0][2]:.2f} b{f[3][t][1]} c{f[3][t][2]}]" for t in (team, team + 2)),
                      f"ball {f[2][0]:.2f},{f[2][1]:.2f},{f[2][2]:.2f}")
    k = max(end, k + 1)
print(f"lobs {cnt}, both closed in > 1 m {both_move}, both pressed {both_press}, both end within 2.5 m {both_near}, both locked at once {both_lock}, death lobs {deaths}, ties {ties}")
