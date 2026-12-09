#!/usr/bin/env python3
"""B990: find the smash clod pool and read its sizes under a chosen replay camera mode.

find <slot> <save_at> <after> <out>: loads <slot> (or with slot 8, starts from scratch state 8 and saves nothing), steps lock-step forcing replays as b990_replay_cam.py does, saves
scratch state 8 at vsync <save_at>, then at the first frame past <after> where the sound manager's MT19937 advances
by exactly 120 (the smash burst), scans EE RAM for 30 entries at a 0x90 stride (alive byte set, position w = 1.0,
a small size, position and speed changed since the frame before) and writes the pool's address to <out>.

save <slot> <at>: steps from <slot> forcing replays and saves scratch state 8 at vsync <at> (the save lands later).

sizes <slot> <pool> <from> [mode]: loads <slot>, steps forcing replays until the pool's alive count jumps from 0 (the
burst) after vsync <from>, optionally writing the camera mode byte (the replay's shot number) <mode> on every frame from vsync <from>, and
prints the burst's 30 clod sizes.
"""
import struct, sys, time
sys.path.insert(0, "tools")
from pine import Pine

VSYNC, GM_PTR, CE_PTR = 0x1d5780, 0x422f80, 0x43b1d0
p = Pine(step=True)


def force(gm, f, state):
    if f & 0xff:
        state[0] = True
    if state[0] and f & 0xff0000 and not f & 0xff:
        p.write32(gm + 0x32c, p.read32(gm + 0x32c) & 0xff00ffff | 0x10000)
        p.write32(gm + 0x350, 1)
        p.write32(gm + 0x35c, p.read32(gm + 0x35c) & ~0xff | 1)
        state[0] = False


def dump():
    return b"".join(p.read_block(a, 0x8000) for a in range(0x100000, 0x2000000, 0x8000))


def scan(before):
    """Pools whose 30 entries all changed on the burst frame (`before`: RAM a frame earlier)."""
    ram = dump()
    hits = []
    for base in range(0, len(ram) - 30 * 0x90 - 0x20, 16):
        ok = True
        for k in range(30):
            e = base + 0x20 + k * 0x90
            w = struct.unpack_from("<f", ram, e + 0x4c)[0]
            s = struct.unpack_from("<f", ram, e + 0x60)[0]
            if ram[e] == 0 or w != 1.0 or not 0.01 < s < 0.5 or ram[e + 0x40:e + 0x60] == before[e + 0x40:e + 0x60]:
                ok = False
                break
        if ok:
            hits.append(0x100000 + base)
    return hits


if sys.argv[1] == "find":
    slot, save_at, after, out = int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
    p.load_state(slot)
    time.sleep(2)
    last = p.next_frame(p.read32(VSYNC))
    gm = p.read32(GM_PTR)
    mt_at = p.read32(p.read32(CE_PTR) + 0x740)
    state, prev = [True], p.read32(mt_at + 0x9c4)
    before = None
    while True:
        v = last = p.next_frame(last)
        force(gm, p.read32(gm + 0x344), state)
        if v == save_at and slot != 8:
            p.save_state(8)
            time.sleep(2)
            print("saved 8 at", v, flush=True)
        idx = p.read32(mt_at + 0x9c4)
        if v > after and (idx - prev) % 624 == 120:
            print("burst at", v, "mode %#x" % p.read8(p.read32(gm + 0xbc) + 0x51), flush=True)
            hits = scan(before)
            print("pool candidates", [hex(h) for h in hits], flush=True)
            open(out, "w").write(" ".join(hex(h) for h in hits) + "\n")
            break
        prev = idx
        if v >= after:
            before = dump()
elif sys.argv[1] == "save":
    # save <slot> <at>: steps lock-step from <slot> forcing replays, saves scratch state 8 at vsync <at>
    p.load_state(int(sys.argv[2]))
    time.sleep(2)
    last = p.next_frame(p.read32(VSYNC))
    gm = p.read32(GM_PTR)
    state = [True]
    while last < int(sys.argv[3]):
        last = p.next_frame(last)
        force(gm, p.read32(gm + 0x344), state)
    p.save_state(8)
    time.sleep(3)
    print("saved 8 near", p.read32(VSYNC), flush=True)
else:
    # sizes <slot> <pool> <from> [mode]: from <slot>, forcing replays, steps until the pool's alive count jumps from
    # 0 (the burst) after vsync <from>, writing the camera mode byte on every frame from <from>; prints its 30 sizes
    slot, pool, poke_from = int(sys.argv[2]), int(sys.argv[3], 16), int(sys.argv[4])
    mode = int(sys.argv[5], 0) if len(sys.argv) > 5 else None
    p.load_state(slot)
    time.sleep(2)
    last = p.next_frame(p.read32(VSYNC))
    gm = p.read32(GM_PTR)
    state, prev = [True], 0
    while True:
        v = last = p.next_frame(last)
        force(gm, p.read32(gm + 0x344), state)
        ch = p.read32(gm + 0xbc)
        b = p.read_block(pool, 0x20 + 30 * 0x90)
        alive = sum(b[0x20 + k * 0x90] != 0 for k in range(30))
        if alive and not prev and v > poke_from:
            break
        prev = alive
        if mode is not None and v >= poke_from:
            p.write32(ch + 0x50, p.read32(ch + 0x50) & ~0xff00 | mode << 8)
    sizes = [struct.unpack_from("<f", b, 0x20 + k * 0x90 + 0x60)[0] for k in range(30)]
    print("burst", v, "mode %#x" % p.read8(ch + 0x51), "alive", alive, "min %.4f max %.4f" % (min(sizes), max(sizes)),
          "sum %.4f" % sum(sizes), flush=True)
    print(" ".join("%.4f" % s for s in sizes))
