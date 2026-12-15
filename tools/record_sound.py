#!/usr/bin/env python3
"""Record the sound command ring every frame from a save-state load, next to the live ball (bot games: slot 5).
Usage: record_sound.py <slot> <frames> <out.bin> [hits]. A PCSX2 copy runs at 1x; the user's own PCSX2: run it slowed (NominalScalar 0.25).
Sample = record_live.py's (u32 vsync + live ball 0x290 + predictor 0x290 + rally block 0x40), the live ball's
first 6 contact records (6 × 0x50, from the pointer at ball+0x8f8; zeros without one), then the sound library's
last positional play (angle, distance, volume: 3 × i32), u32 n and the n ring commands
({cmd, voice, word8, wordC}) the EE wrote since the previous sample. With `hits`, the hit sound's inputs go
between the play and n: effects object +0xb8..+0x100 (0xd0 shot kind, per-player 8-byte records at +0xd8),
0x422fa0..0x422fc0 (player count, character ids), 0x423040..0x423080 (hitter, hit count), gm+0x340 8 bytes,
the court marker matrix 8 (*(gm+0xb8) + 0xd130 + 8·0x40, 0x40) and players 0/1 +0x3e90..+0x3fb0.
With `vel=V,x,y,z` the live ball's velocity is overwritten once right after vsync V (as research/journal/2026-10-12-b85-net-words/scripts/b85_net_rec.py:
B598 sends the ball into the net) and only frames from V − 30 on are written.
Other releases (rec.DISCS): the sound manager, command ring and rally block move with the boot-program data, the
match globals (0x422f80.., 0x423f80) with the globals; struct offsets stay the US ones, except the Japanese player
record's swing state, 0x290 lower (tools/record_jp.py): its players' block is read from +0x3c00 (the US +0x3e90's
fields up to its +0x3f20 line up; the court marker matrix is the US offset, unchecked there)."""
import struct, sys, time
from pine import Pine
from rec import u32, disc

p, want, out = Pine(step=True), int(sys.argv[2]), open(sys.argv[3], "wb")
d = disc(p)
boot, glob = d["rally"] - 0x3165f0, d["globals"] - 0x422f80
swing = 0x3e90 - (0x290 if p.game_id() == "SCPS-15113" else 0)
VSYNC, GM_PTR, SND_PTR, RING, HEAD = d["vsync"], 0x422f80 + glob, 0x312540 + boot, 0x305000 + boot, 0x304fc0 + boot
p.load_state(int(sys.argv[1]))
time.sleep(0.3)
gm, snd = p.read32(GM_PTR), p.read32(SND_PTR)
ball = p.read32(gm + 0x88)
hits = "hits" in sys.argv[4:]
vel = next(([float(x) for x in a[4:].split(",")] for a in sys.argv[4:] if a.startswith("vel=")), None)
r = [(p.read32(gm + 0x88), 0x290), (p.read32(gm + 0x98), 0x290), (0x3165f0 + boot, 0x40), (snd + 8, 16)]
if hits:
    r += [(p.read32(0x423f80 + glob) + 0xb8, 0x48), (0x422fa0 + glob, 0x20), (0x423040 + glob, 0x40), (gm + 0x340, 8),
          (p.read32(gm + 0xb8) + 0xd130 + 8 * 0x40, 0x40)] + [(p.read32(gm + 0xa8 + 4 * i) + swing, 0x120) for i in range(2)]
r += [(HEAD, 8)]
last, n, head = p.read32(VSYNC), 0, p.read32(HEAD) % 1024
while n < want:
    v = p.next_frame(last)
    if v != last + 1:
        print(f"missed frames {last + 1}..{v - 1}", flush=True)
    last = v
    if vel and v < vel[0] - 30:
        head = p.read32(HEAD) % 1024
        continue
    a = p.settle(r, v)
    if a is None:
        print(f"missed frame {v} (it ticked mid-read)", flush=True)
        continue
    h = struct.unpack_from("<I", a, len(a) - 8)[0] % 1024
    k = (h - head) % 1024
    cmds = p.read_regions([(RING + 16 * head, 16 * min(k, 1024 - head)), (RING, 16 * max(0, head + k - 1024))]) if k else b""
    head = h
    c = p.read32(ball + 0x8f8)
    contacts = p.read_regions([(c, 6 * 0x50)]) if c else bytes(6 * 0x50)
    fixed = 4 + 0x290 * 2 + 0x40
    out.write(struct.pack("<I", v) + a[:fixed - 4] + contacts + a[fixed:-8] + struct.pack("<I", k) + cmds)
    n += 1
    if vel and v == int(vel[0]):
        for k, x in enumerate(vel[1:]):
            p.write32(ball + 0x130 + 4 * k, u32(x))
        print(f"velocity written after vsync {v}", flush=True)
    if n % 1200 == 0: print(n, flush=True)
print("done", n)
