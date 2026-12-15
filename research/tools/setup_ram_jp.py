#!/usr/bin/env python3
"""B1105: the Japanese release's (SCPS-15113) match setup in RAM, in the record layout of
research/journal/2026-10-08-p3d3-setup-draws/scripts/p3d3_setup_ram.py, for rng.rs setup_draws_like_the_game.
Usage: setup_ram_jp.py out.bin state.p2s...   (fixtures/m163a1a/jp-bot-intro.p2s, jp-bot-match.p2s)

Japanese places: globals 0x1900 above the US ones (match object pointer 0x424880: court +0x10, players +0x24,
match seed +0xbc, games +0xc4, sets +0xc8), rand() state 0x1b6fa8 (u64), a player's voice-bank b flag at +0x1548
(the US +0x17d8 less 0x290, the same neighbours), its AI object at +0x80, the AI generator 0x428a30, the weather
schedule and wind at match object +0xd8 / +0x11c as in the US game.
The Japanese game has no gallery pick (no used flags in its sound manager, no shared draw for one), so the pick is
written as 0xffffffff and the used flags as 0."""
import struct, sys, zipfile

out = open(sys.argv[1], "wb")
G = 0x424880
for f in sys.argv[2:]:
    z = zipfile.ZipFile(f)
    m = z.read(next(n for n in z.namelist() if "eeMemory" in n))
    r = lambda a: struct.unpack_from("<I", m, a)[0]
    gm, n = r(G), r(G + 0x24)
    assert 0 < gm < 0x2000000 and 0 < n <= 4, f"{f}: not in a match"
    rec = struct.pack("<5I", r(G + 0x10), n, r(G + 0xc4), r(G + 0xc8), r(G + 0xbc)) + m[0x1b6fa8:][:8]
    for i in range(4):
        p = r(gm + 0xa8 + 4 * i) if i < n else 0
        rec += struct.pack("<2I", r(p + 0x1548) if p else 0, int(bool(p and r(p + 0x80))))
    rec += struct.pack("<I", 0xffffffff) + bytes(4)
    rec += m[0x428a30:][:0x9d0] + m[gm + 0xd8:][:65] + bytes(3) + m[gm + 0x11c:][:65 * 8]
    out.write(rec)
    print(f, "court", r(G + 0x10), "players", n, "banks", [r(r(gm + 0xa8 + 4 * i) + 0x1548) for i in range(n)])
