#!/usr/bin/env python3
"""B861: who of a doubles team goes for a lob. Loads save slot <slot> and logs, for every frame it sees (PCSX2 may run
faster than 1x: frames it misses are skipped), one text line: vsync, match phase gm+0x55, rally shot count, last
hitter, the live ball's position, and per player its position (+0x3d70), contact branch (+0x3ec1), countdown
(+0x3ec4) and framed flag (+0x3f06). One PINE batch per frame (--lob adds a read and a write per swinging player). Usage: b861_lob_rec.py <slot> <seconds> [seed] > log; a seed overwrites one word of the AI generator's state after
the load, so the match plays out differently (a new sample of rallies).
Read by b861_lob_scan.py --text.
B861a flags: --human drives player 0 (a human in slots 3 and 4) through the virtual pad (tools/vpad.py, the server
tools/pcsx2-hst.sh starts): ✕ about every second outside a rally (serves and skips replays: △ there would switch the
replay camera and hold the replay); in a rally, on a random half of the balls coming to
its team it steers toward the ball and presses △ (lob) when the ball is near, with jittered timing so some hits are
mis-hits (framed: death lobs); on the other half it stands still, so its CPU partner has to take the ball.
--lob pokes the pressed shot (+0x3ee4) of players 1-3 to 4 (△ lob) once their swing countdown starts, as N4a did,
so lobs come at both teams. Usage: b861_lob_rec.py <slot> <seconds> [seed] [--human] [--lob]"""
import os, random, struct, sys, time
sys.path.insert(0, "tools")
from pine import Pine

VSYNC, GM_PTR, HITTER, SHOTS, AI_MT = 0x1d5780, 0x422f80, 0x423058, 0x423060, 0x427130
flags = {a for a in sys.argv[1:] if a.startswith("--")}
args = [a for a in sys.argv[1:] if not a.startswith("--")]
human, force_lob = "--human" in flags, "--lob" in flags
slot, secs = int(args[0]), float(args[1])
FIFO = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), f"hst-vpad{os.environ.get('HST_PCSX2', '')}.fifo")
def pad(*c):
    with open(FIFO, "w") as w:  # the server takes one batch per open
        w.write("\n".join(c) + "\n")
p = Pine()
p.load_state(slot)
time.sleep(2)  # the load lands asynchronously
if len(args) > 2:
    seed = int(args[2])
    random.seed(seed)
    p.write32(AI_MT + 4 * (1 + seed % 600), (seed * 2654435761) & 0xffffffff)
gm = p.read32(GM_PTR)
ball = p.read32(gm + 0x88)
players = [p.read32(gm + 0xa8 + 4 * i) for i in range(4)]
regions = [(gm + 0x50, 8), (HITTER, 16), (ball + 0xe0, 16)]
for a in players:
    regions += [(a + 0x3d70, 16), (a + 0x3ec0, 8), (a + 0x3f00, 8)]
end, last = time.monotonic() + secs, None
chase, next_press, stick, rally_shots, prev_bz = False, 0.0, (0, 0), None, 0.0
def drive(ph, shots, hitter, bx, by, bz, px, pz):
    """One frame of the human: (stick, the button to press now or None)."""
    global chase, next_press, stick, rally_shots, prev_bz
    now, s = time.monotonic(), 1 if pz < 0 else -1  # s: stick right = +x on the near (-z) end
    coming = (bz - prev_bz) * s < 0  # flying toward our end
    prev_bz = bz
    if ph != 3:  # outside a rally: ✕ now and then (serves, skips replays; the first press after a load or a point is ignored)
        want = (0, 0)
        press = now >= next_press
        if press: next_press = now + 1.0
        rally_shots = None
        return want, "cross" if press else None
    if shots != rally_shots:
        rally_shots = shots
        chase = hitter >= 0 and hitter & 1 == 1 and random.random() < 0.5
    if not (chase and coming):
        return (0, 0), None
    dx = (bx - px) * s
    want = (max(-1, min(1, dx / 1.5)) if abs(dx) > 0.3 else 0, 0)
    near = ((bx - px) ** 2 + (bz - pz) ** 2) ** .5 < 4.0 + random.uniform(-1.5, 1.5)
    press = near and now >= next_press
    if press: next_press = now + 0.4
    return want, "triangle" if press else None
while time.monotonic() < end:
    v = p.read32(VSYNC)
    if v == last:
        continue
    if p.read32(GM_PTR) != gm:
        print("match over", flush=True)
        break
    b = p.read_regions(regions)
    if p.read32(VSYNC) != v:
        continue  # torn
    last = v
    ph = b[5]
    if force_lob:
        for k in (1, 2, 3):
            if struct.unpack_from("<i", b, 40 + 32 * k + 20)[0] >= 0 and p.read32(players[k] + 0x3ee4) != 4:
                p.write32(players[k] + 0x3ee4, 4)
    hitter, = struct.unpack_from("<i", b, 8)
    shots, = struct.unpack_from("<i", b, 16)
    bx, by, bz = struct.unpack_from("<3f", b, 24)
    if human:
        want, press = drive(ph, shots, hitter, bx, by, bz, *struct.unpack_from("<f4xf", b, 40))
        cmds = [f"stick l {want[0]} {want[1]}"] if want != stick else []
        stick = want
        if press: cmds.append(f"press {press} 80")
        if cmds: pad(*cmds)
    out = [f"{v} {ph} {shots} {hitter} {bx:.3f} {by:.3f} {bz:.3f}"]
    o = 40
    for _ in players:
        x, y, z = struct.unpack_from("<3f", b, o)
        br, cd = b[o + 17], struct.unpack_from("<i", b, o + 20)[0]
        fr = b[o + 24 + 6]
        out.append(f"{x:.3f} {z:.3f} {br} {cd} {fr}")
        o += 32
    print(" ".join(out), flush=False)
if human: pad("release")
print("done", flush=True)
