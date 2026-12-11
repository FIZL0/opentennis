#!/usr/bin/env python3
"""Log every aim choice of the Japanese release's (SCPS-15113) AI from a save-state load: the singles return-of-serve
and rally choosers, as `record_ai_aim.py <slot> <frames> <out> singles` does on the US game (B1106), or with `doubles`
the doubles chooser (0x3d4650) as `record_ai_aim.py <slot> <frames> <out>` does (B1122, from
fixtures/b1122/jp-bot-doubles.p2s). Boot it as
record_jp.py says (`HST_ISO=fixtures/discs/SCPS-15113.iso tools/pcsx2-hst.sh`, a fixtures/m163a1a/jp-bot-*.p2s state
copied to the copy's sstates as `SCPS-15113 (A35F68F7).0N.p2s`).
Usage: record_jp_aim.py <slot> <frames> <out.bin> [doubles].

Same patching and the same record as record_ai_aim.py's singles records, so one decoder reads both. The choosers'
entries were found by matching the US routines' instructions with immediates and jump targets masked (one exact
match each). The Japanese layout (record_jp.py) moves the frame clock, the AI generator (0x1900 up, like the globals)
and the player's position (+0x3ae0/+0x3ae8, 0x290 below the US one); its singles AI object is laid out as the US
singles one; the player's TParam copy (*(AI+8)) holds the three reach heights at +0xac/+0xb0/+0xb4, 0x30 below the
US (its record drops 0x30 bytes before them); the side (+0x12b0) and the opponent's hand byte path are as in the US.
Singles records hold formation 0. Doubles records: the player, its partner (+0xec) and the two opponents (+0xe4,
+0xe8) at 0x290..0x2ac as on the US game, and the formation byte at the player's +0x13c0 (US +0x13f4: every read of
it in the doubles routines moved by 0x34), no reach heights or hand byte."""
import sys, time
from pine import Pine
from rec import lw, lbu, sw, lui, addiu, bne, j, jr, li

VSYNC, STUB, PTR, SAVE, BUF, END = 0x1d7b80, 0x1e00000, 0x1e00f00, 0x1e00f10, 0x1e01000, 0x1f80000
MT, REC = 0x428a30, 0xc90
POS, SIDE, HEIGHTS = 0x3ae0, 0x12b0, (0xac, 0xb0, 0xb4)
DOUBLES = sys.argv[4:5] == ["doubles"]
FORMATION = 0x13c0
HOOKS = [(0x3d4650, 3)] if DOUBLES else [(0x3cde10, 1), (0x3ce590, 2)]   # doubles; singles return of serve, rally
# (pointer in the AI, record offset of x, z): own, partner, the two opponents; singles own, opponent
PLAYERS = [(4, 0x290), (0xec, 0x298), (0xe4, 0x2a0), (0xe8, 0x2a8)] if DOUBLES else [(4, 0x290), (0xd4, 0x2a0)]
EXIT = STUB + 0x800


def copy(src, n, at):
    """n words from src (a register) to the record's +at (t1 the record); uses t2..t5."""
    return [addiu("t2", src, 0), addiu("t3", "t1", at), addiu("t4", "zero", n),
            lw("t5", 0, "t2"), sw("t5", 0, "t3"), addiu("t2", "t2", 4), addiu("t3", "t3", 4), addiu("t4", "t4", -1),
            bne("t4", "zero", -6), 0]


def record(tag, ai):
    """Append a record for the AI in register `ai` (not t1..t6)."""
    return ([lui("t0", PTR >> 16), lw("t1", PTR & 0xffff, "t0"), addiu("t2", "zero", tag), sw("t2", 0, "t1"),
             lui("t2", VSYNC >> 16), lw("t2", VSYNC & 0xffff, "t2"), sw("t2", 4, "t1"), sw(ai, 8, "t1"),
             sw("zero", 12, "t1")]
            + copy(ai, 0xa0, 0x10)
            + sum(([lw("t6", obj, ai), lw("t2", POS, "t6"), sw("t2", at, "t1"), lw("t2", POS + 8, "t6"),
                    sw("t2", at + 4, "t1")] for obj, at in PLAYERS), [])
            + [lw("t6", 4, ai), lw("t2", SIDE, "t6"), sw("t2", 0x2b0, "t1")]
            + ([lbu("t2", FORMATION, "t6"), sw("t2", 0x2b4, "t1")] if DOUBLES else [sw("zero", 0x2b4, "t1")])
            + ([] if DOUBLES else
               [lw("t6", 0xd4, ai), lw("t6", 0x54, "t6"), lw("t6", 0, "t6"), lw("t6", 0, "t6"), lbu("t2", 0x135, "t6"),
               sw("t2", 0x2ac, "t1"), lw("t6", 8, ai), lw("t2", HEIGHTS[0], "t6"), sw("t2", 0x298, "t1"),
               lw("t2", HEIGHTS[1], "t6"), sw("t2", 0x29c, "t1"), lw("t2", HEIGHTS[2], "t6"), sw("t2", 0x2a8, "t1")])
            + li("t6", MT) + copy("t6", 0x9c8 // 4, 0x2c0)
            + [lui("t0", PTR >> 16), lw("t1", PTR & 0xffff, "t0"), addiu("t1", "t1", REC), sw("t1", PTR & 0xffff, "t0")])


def entry(tag, at, first, second):
    return (record(tag, "a0") + [lui("t0", SAVE >> 16), sw("ra", SAVE & 0xffff, "t0"), sw("a0", (SAVE & 0xffff) + 4, "t0")]
            + li("ra", EXIT) + [first, second, j(at + 8), 0])


def leave():
    return ([lui("t0", SAVE >> 16), lw("t6", (SAVE & 0xffff) + 4, "t0"), addiu("a0", "t6", 0)] + record(0x10, "a0")
            + [lui("t0", SAVE >> 16), lw("ra", SAVE & 0xffff, "t0"), jr("ra"), 0])


slot, want, out = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
p = Pine()
p.load_state(slot)
# the load lands late: patches written before it are overwritten by the state's own RAM and the clock jumps (B1122)
time.sleep(1)
t0 = p.read32(VSYNC)
while p.read32(VSYNC) - t0 < 5: time.sleep(0.05)
orig = []
for k, (at, tag) in enumerate(HOOKS):
    a, b = p.read32(at), p.read32(at + 4)
    if a >> 16 != 0x27bd:
        sys.exit(f"hook {at:#x}: found {a:#010x}, expected addiu sp (not the Japanese game, or the state didn't load)")
    orig.append((at, a, b))
    for n, w in enumerate(entry(tag, at, a, b)):
        p.write32(STUB + 0x400 * k + 4 * n, w)
for n, w in enumerate(leave()):
    p.write32(EXIT + 4 * n, w)
p.write32(PTR, BUF)
for k, (at, a, b) in enumerate(orig):
    p.write32(at, j(STUB + 0x400 * k))
    p.write32(at + 4, 0)
v0 = p.read32(VSYNC)
try:
    while (now := p.read32(VSYNC)) >= v0 and now - v0 < want and p.read32(PTR) < END - 2 * REC:
        time.sleep(0.5)
    if now < v0:
        sys.exit("the frame clock went back: the state load landed after the patches, re-run")
finally:
    for at, a, b in orig:
        p.write32(at + 4, b)
        p.write32(at, a)
time.sleep(0.2)
end = p.read32(PTR)
# in chunks: one PINE batch for the whole buffer (0xb0000 bytes here) fails
size = (end - BUF + 7) & ~7
data = b"".join(p.read_block(a, min(0x8000, BUF + size - a)) for a in range(BUF, BUF + size, 0x8000))[: end - BUF]
open(out, "wb").write(data)
print("done", (end - BUF) // REC, "records over", p.read32(VSYNC) - v0, "frames")
