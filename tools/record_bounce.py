#!/usr/bin/env python3
"""Record the ball-bounce effects (the character-effect manager's bounce object) every frame from a save-state load
(bot games: slot 5). Usage: record_bounce.py <slot> <frames> <out.bin>.

Header: u32 court, then per model (ballbound, smash chakudan) u32 MOR entry count, u32 MTA entry count.
Sample: u32 vsync + 4 pad, bounce object 0xfc0, effects object 0x100, ball 0x290, its first 3 contact records
(0x50 each, zeros while it has none), then per model: model 0x80, mesh +0xe0..+0x140, MOR player 0x30, MTA player
0x30, the MOR entries (0x28 each), the MTA entries (0x20 each).

BOUNCE_RAIN=<weather> (2/3 rain) writes every game of the match's weather schedule (match object +0xd8, 65 bytes) at
the start, so the game's own weather change brings the rain at the next point (poking only the current weather byte
doesn't run that change, and the court never gets wet: R1 journal); a third model (the bounce object's run/spray, +0x54) is then recorded
after the other two, its counts after theirs in the header. BOUNCE_LOBS=1,3 forces those players' strokes to lobs
every frame (research/smash_mark_rec.py), so the other team smashes: smash landings in a bot match. BOUNCE_DRY=<vsync>
dries the court every frame from that vsync on (the run object's +0xa090 and the bounce object's wet flag +0xd13 to 0,
its raises-dust flag +0xd12, which rain clears, to 1: only for a court that raises dust, like court 6): a smash already
hit in rain then lands as on a dry court, raising the dust cloud (B1126). BOUNCE_CLODS=1 appends to each sample, after
the models, the sound manager's MT19937 (0x9c8) and the bounce debris object's four particle pools (0x1100 each: a
0x20 head, then 30 bits of 0x90; the first two are the ones a first bounce fills, the third the smash clods) (B1130)."""
import os, struct, sys, time
from pine import Pine
import rec
from quiet import Quiet

p, want, out = Pine(step=True), int(sys.argv[2]), open(sys.argv[3], "wb")
d = rec.disc(p)  # any release: the same pointers at the same offsets from the globals
G = d["globals"]
VSYNC, GM_PTR, FX_PTR, CE_PTR, COURT = d["vsync"], G, G + 0x1000, G + 0x18250, G + 0x10
p.load_state(int(sys.argv[1]))
time.sleep(2)  # the load lands asynchronously; pointers read before it are stale
gm, fx = p.read32(GM_PTR), p.read32(FX_PTR)
bo, ball = p.read32(p.read32(CE_PTR) + 0x71c), p.read32(gm + 0x88)
r = [(bo, 0xfc0), (fx, 0x100), (ball, 0x290)]
head = [p.read32(COURT)]
models = []
RAIN, DRY = os.environ.get("BOUNCE_RAIN"), int(os.environ.get("BOUNCE_DRY", "0"))
CLODS = os.environ.get("BOUNCE_CLODS") == "1"
LOBS = [int(k) for k in os.environ.get("BOUNCE_LOBS", "").split(",") if k]
for off in (0x50, 0x74) + ((0x54,) if RAIN else ()):
    m = p.read32(bo + off)
    mor, mta = p.read32(p.read32(m) + 0xc), p.read32(p.read32(m + 12) + 0xc)
    nm, nt = p.read32(mor + 8), p.read32(mta + 8)
    me, te = [p.read32(p.read32(mor + 0xc) + 4 * i) for i in range(nm)], [p.read32(p.read32(mta + 0xc) + 4 * i) for i in range(nt)]
    models += [(m, 0x80), (p.read32(p.read32(m)) + 0xe0, 0x60), (mor, 0x30), (mta, 0x30)] + [(e, 0x28) for e in me] + [(e, 0x20) for e in te]
    head += [nm, nt]
out.write(struct.pack(f"<{len(head)}I", *head))


pl = [p.read32(gm + 0xa8 + 4 * k) for k in range(4)]


if RAIN:
    for k in range(0, 68, 4):  # 65 schedule bytes, rounded up to whole words (the next is the first wind's speed: 0)
        p.write32(gm + 0xd8 + k, int(RAIN) * 0x01010101 if k < 64 else p.read32(gm + 0xd8 + k) & ~0xff | int(RAIN))


run = p.read32(p.read32(CE_PTR) + 0x720)
if CLODS:
    ce = p.read32(CE_PTR)
    debris = p.read32(ce + 0x730)
    models += [(p.read32(ce + 0x740), 0x9c8), (p.read32(debris + 0x60), 0x4400)]


def poke():
    if DRY and p.read32(VSYNC) >= DRY:
        p.write32(run + 0xa090, 0)
        p.write32(bo + 0xd10, p.read32(bo + 0xd10) & 0xffff | 0x10000)
    for k in LOBS:
        if p.read32(pl[k] + 0x3ec4) < 0x80000000 and p.read32(pl[k] + 0x3ee4) != 4:
            p.write32(pl[k] + 0x3ee4, 4)


def grab():
    poke()
    c = p.read32(ball + 0x8f8)
    ok = 0x100000 <= c < 0x2000000 - 0xf0 and c % 8 == 0  # a stale pointer between points fails the batch
    if not ok:
        d = p.read_regions(r + models)
        return d[:len(d) - sum(n for _, n in models)] + bytes(0xf0) + d[len(d) - sum(n for _, n in models):]
    return p.read_regions(r + [(c, 0xf0)] + models)


Quiet(p, VSYNC, gm, out, pad=8).run(want, grab)
