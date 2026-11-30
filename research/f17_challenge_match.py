#!/usr/bin/env python3
"""F17: play a Challenge match in the original from a save state and log every score change.
Usage: f17_challenge_match.py <slot> <max_seconds> [pokes] > log. pokes: comma list, one per game in order (game 0
first): '-' leaves it (pokes run before the game's first serve, after F17_SAVE_AT's save), a number sets side 0's points to it at the game's first serve, 'd' sets both sides to 3 (deuce).  P1 (human, side 0) is driven by the virtual pad: during the
serve and rally phases it taps Circle (serve toss/hit, and shots with auto-run) every ~0.5 s. Prints one line per
frame where points / games / sets / deuce bytes / phase change, then 'END' when the sets count changes (match over).
Addresses as in research/gameinfo_poke.py: points 0x423064, games 0x42306c, sets 0x423074 (2 ints each),
deuce/advantage bytes 0x316620..0x31662c, match phase gm+0x55 (gm = *0x422f80)."""
import os, struct, sys, time
sys.path.insert(0, 'tools')
from pine import Pine
import vpad

GM = 0x422f80
p = Pine(); p.load_state(int(sys.argv[1])); time.sleep(0.5)
for kv in filter(None, os.environ.get('F17_POKE32', '').split(',')):  # addr=value (hex addr), right after the load
    a, v = kv.split('='); p.write32(int(a, 16), int(v)); print('POKE32', a, v, flush=True)
SAVE_AT = int(os.environ['F17_SAVE_AT']) if 'F17_SAVE_AT' in os.environ else None  # save to slot 8 there, stop
POKES = sys.argv[3].split(',') if len(sys.argv) > 3 else []; done = set()
t0 = time.monotonic(); last = p.read32(0x1d5780); prev = None; n = 0; end_at = None
while time.monotonic() - t0 < float(sys.argv[2]):
    v = last = p.next_frame(last)
    n += 1
    gm = p.read32(GM)
    if not gm: continue
    g = p.read_regions([(gm + 0x50, 8), (0x423064, 0x18), (0x316620, 0x10), (0xec0680, 8), (0xec0710, 8)])
    phase = g[5]
    pts = struct.unpack_from('<6i', g, 8)
    deuce = bytes(g[32:48])
    sums = struct.unpack_from('<4i', g, 48)  # side 0 sum, avg, side 1 rating, sum (the stats block, found by value scan)
    k = (phase, pts, deuce, sums[0], sums[3])
    games = pts[2] + pts[3]
    if SAVE_AT is not None and phase == 2 and games == SAVE_AT:
        p.save_state(8); time.sleep(2); print('SAVED 8 at game', games, flush=True); break
    if phase == 2 and pts[0:2] == (0, 0) and games < len(POKES) and games not in done:
        done.add(games); w = POKES[games]
        if w == 'd': p.write32(0x423064, 3); p.write32(0x423068, 3)
        elif w != '-': p.write32(0x423064, int(w))
        if w != '-': print('POKE game', games, w, flush=True); continue
    if phase in (2, 3) and n % 30 == 0 and end_at is None: vpad.send(['press circle 80'])
    if k != prev:
        print(v, 'phase', phase, 'points', pts[0:2], 'games', pts[2:4], 'sets', pts[4:6], 'deuce', deuce.hex(), 'sums', (sums[0], sums[3]), flush=True)
        prev = k
        if (pts[4] or pts[5]) and end_at is None: end_at = time.monotonic(); print('END', flush=True)
    if end_at and time.monotonic() - end_at > 8: break
for a in os.environ.get('F17_READ', '').split(','):  # hex addrs to print at the end (ints)
    if a: print('READ', a, struct.unpack('<i', struct.pack('<I', p.read32(int(a, 16))))[0], flush=True)
