#!/usr/bin/env python3
"""record_ai_rally.py (HST_SINGLES=1) for the Japanese release (SCPS-15113, B1123): the singles AI's receive, NET
and BASE routines call by call from a save-state load, in the US record layout, so ai_rally.rs reads both (it only
takes the Japanese AIParam table base 0x319600 and its 0x110-byte records). Boot the Japanese disc with
`HST_ISO=fixtures/discs/SCPS-15113.iso tools/pcsx2-hst.sh` and put fixtures/m163a1a/jp-bot-intro.p2s (Eleanor vs
Jun, both CPUs, singles) in the copy's sstates as `SCPS-15113 (A35F68F7).08.p2s`.
Usage: record_jp_rally.py <slot> <frames> <out.bin> [tags, default 1,2,3]; HST_AI=k:row:level[,...] as in the US
tool (Japanese rows: TABLE + row * ROW).

Japanese addresses (the routines found by matching the US ones' instructions with immediates and jump targets
masked, journal 2026-12-10-b1106-jp-ai-recordings): singles receive 0x3cb250, NET 0x3cbcf0, BASE 0x3cc940,
generator draw 0x19e730 with the AI's MT at 0x428a30, frame clock 0x1d7b80. Globals, the AI's path copy 0x426790,
the seen flags 0x428950 and the path stamps 0x428a08/0x428a10 sit 0x1900 above the US ones; the stamina floor is
0x3fea78. The match object, the ball, the path object and the singles AI object are laid out as in the US.

Field offsets that moved, read off the paired US/Japanese routines (every load/store of the singles receive, NET,
BASE, update and message routines and their callees, aligned instruction by instruction, journal
2026-12-10-b1123-jp-rally-recordings): the player record's +0x1370..+0x1390 block and +0x13f0 sit 0x34 lower,
+0x3050..+0x3ec4 0x290 lower, +0x3f90.. 0x2a0 lower; the character record's (*(ai+8)) floats +0xd0.. 0x30 lower,
its head +0..+0x10 in place.

File and record: as record_ai_rally.py's singles records (b"AIRL", u32 0, the generator block at the first draw,
then entry/exit records of REC bytes plus the path tail), every region at its US record offset."""
import os, sys, time
from pine import Pine
from rec import lw, lbu, sw, lui, addiu, sll, srl, addu, subu, sltu, slt, j, jr, li, br, assemble

VSYNC, GM_PTR, MT, DRAW = 0x1d7b80, 0x424880, 0x428a30, 0x19e730
TABLE, ROW = 0x319600, 0x110
PLAYERS, GLOBALS, SEEN, STAMP, STAMPS, FLOOR = 0x4248a4, 0x424940, 0x428950, 0x428a08, 0x428a10, 0x3fea78
CODE, DATA, SNAP, SCRATCH, BUF, END = 0x1e02000, 0x1e00000, 0x1e01000, 0x1e10000, 0x1e30000, 0x1f80000
PTR, CNT = DATA, DATA + 4
D = DATA & 0xffff
ARGS = ["a0", "a1", "a2"]
REC, CACHE, MAXPATH = 0x780, 0x426790, 180
HOOKS = {1: 0x3cb250, 2: 0x3cbcf0, 3: 0x3cc940}
# (US record offset, Japanese player offset, bytes); the US player offset in the comment
PLAYER = [(0x340, 0x12b0, 0x20),  # +0x12b0
          (0x360, 0x133c, 0x20),  # +0x1370
          (0x380, 0x13bc, 0x10),  # +0x13f0
          (0x390, 0x2dc0, 0x10),  # +0x3050
          (0x3a0, 0x3660, 0x10),  # +0x38f0
          (0x3b0, 0x3800, 0xd0),  # +0x3a90
          (0x480, 0x3ad0, 0x20),  # +0x3d60
          (0x4a0, 0x3b60, 0x20),  # +0x3df0
          (0x4c0, 0x3c30, 0x10),  # +0x3ec0
          (0x4d0, 0x3cf0, 0x20),  # +0x3f90
          (0x4f0, 0x3c00, 0x10)]  # +0x3e90
# (at, source: base and the offsets to load through, first offset, bytes)
REGIONS = ([(0x40, ("abs", GLOBALS), 0, 0x30), (0x80, ("ai",), 0, 0x280), (0x300, ("ai", 8), 0xa0, 0x40)]
           + [(at, ("ai", 4), off, n) for at, off, n in PLAYER]
           + [(0x500, ("ai", 0xd4), 0x3ae0, 0x10), (0x520, ("ai", 0xd4, 0x54, 0, 0), 0x134, 0x10),
              (0x540, ("abs", GM_PTR, 0, 0x88), 0xe0, 0x10), (0x550, ("abs", GM_PTR, 0, 0x88), 0x220, 0x10),
              (0x560, ("abs", GM_PTR, 0, 0xa4), 0x50, 0xe0), (0x640, ("abs", SEEN), 0, 0xc0),
              (0x700, ("ai", 8), 0, 0x10), (0x710, ("abs", GM_PTR, 0, 0x88), 0x8c0, 0x10),
              (0x730, ("sp",), -0x20, 0x10), (0x740, ("abs", GM_PTR, 0, 0xa4), 0x1f0, 0x10)])


def copyn(src, nreg, at):
    """nreg (a register, > 0) words from register src to the record's +at (t5 the record); uses t7..t9, v1."""
    lbl = f"c{copyn.n}"
    copyn.n += 1
    return [addiu("t7", src, 0), addiu("t8", "t5", at), addiu("t9", nreg, 0), lbl,
            lw("v1", 0, "t7"), sw("v1", 0, "t8"), addiu("t7", "t7", 4), addiu("t8", "t8", 4), addiu("t9", "t9", -1),
            br(5, "t9", "zero", lbl), 0]
copyn.n = 0


def copy(src, n, at): return [addiu("t9", "zero", n)] + copyn(src, "t9", at)


def scratch_of(tag): return SCRATCH + 0x8000 * tag


def save(tag): return DATA + 0x100 + 0x40 * tag  # ra, a0..a2, size, 2 temps


def exit_at(tag): return CODE + 0x2000 * tag + 0x1000


def ram_check(reg, bad):
    """Branch to `bad` unless reg is in 0x100000..0x2000000; uses t6."""
    return [*li("t6", 0x100000), sltu("t6", reg, "t6"), br(5, "t6", "zero", bad), 0,
            *li("t6", 0x2000000), sltu("t6", reg, "t6"), br(4, "t6", "zero", bad), 0]


def record(tag, size, exit):
    """Build a record into t5 from the saved arguments; t4 = DATA; uses t6..t9, v1."""
    s = save(tag) & 0xffff
    p = [addiu("t6", "zero", tag | (0x100 if exit else 0)), sw("t6", 0, "t5"), sw(size, 4, "t5"),
         *li("t6", VSYNC), lw("t6", 0, "t6"), sw("t6", 8, "t5"), lw("t6", CNT & 0xffff, "t4"), sw("t6", 12, "t5")]
    for k in range(3):
        p += [lw("t6", s + 4 + 4 * k, "t4"), sw("t6", 0x10 + 4 * k, "t5")]
    p += [sw("v0" if exit else "zero", 0x1c, "t5")]
    p += [lw("t6", s + 8, "t4")] + copy("t6", 4, 0x20) + [lw("t6", s + 12, "t4"), lw("t6", 0, "t6"), sw("t6", 0x30, "t5")]
    p += [*li("t6", GM_PTR), lw("t6", 0, "t6"), lw("t7", 0x58, "t6"), sw("t7", 0x34, "t5"), lbu("t7", 0x55, "t6"),
          sw("t7", 0x38, "t5"), *li("t6", PLAYERS), lw("t6", 0, "t6"), sw("t6", 0x3c, "t5")]
    for a, at in [(STAMP, 0x70), (STAMPS, 0x74), (FLOOR, 0x78)]:
        p += [*li("t6", a), lw("t6", 0, "t6"), sw("t6", at, "t5")]
    p += [sw("zero", 0x7c, "t5")]
    for at, src, off, n in REGIONS:
        if src[0] == "ai":
            p += [lw("t6", s + 4, "t4")] + [lw("t6", o, "t6") for o in src[1:]]
        elif src[0] == "sp":
            p += [addiu("t6", "sp", 0)]
        else:
            p += li("t6", src[1]) + [lw("t6", o, "t6") for o in src[2:]]
        p += [addiu("t6", "t6", off)] + copy("t6", n // 4, at)
    return p


def entry(tag, first, second):
    s = save(tag) & 0xffff
    busy = D + 0x34 + 4 * tag
    p = [lui("t4", DATA >> 16), lw("t6", busy, "t4"), br(5, "t6", "zero", "bad"), 0]
    # a nested call (busy) or one whose pointers aren't in RAM runs unhooked and is counted
    p += ram_check("a0", "bad")
    for o in (4, 8, 0xd4):
        p += [lw("t7", o, "a0")] + ram_check("t7", "bad")
    for o in (0x88, 0xa4):
        p += [*li("t7", GM_PTR), lw("t7", 0, "t7"), lw("t7", o, "t7")] + ram_check("t7", "bad")
    p += [addiu("t6", "zero", 1), sw("t6", busy, "t4"), sw("ra", s, "t4")] + [sw(r, s + 4 + 4 * k, "t4") for k, r in enumerate(ARGS)]
    # the path object's entries: t2 = first, t3 = count (0..MAXPATH)
    p += [*li("t6", GM_PTR), lw("t6", 0, "t6"), lw("t6", 0xa4, "t6"), lw("t7", 0x58, "t6"), lw("t8", 0x54, "t6"),
          subu("t3", "t8", "t7"), slt("t9", "t3", "zero"), br(4, "t9", "zero", "pos"), 0, addiu("t3", "zero", 0), "pos",
          addiu("t9", "zero", MAXPATH + 1), slt("t9", "t3", "t9"), br(5, "t9", "zero", "fits"), 0, addiu("t3", "zero", MAXPATH), "fits",
          lw("t2", 0x50, "t6"), sll("t8", "t7", 5), sll("t7", "t7", 4), addu("t7", "t7", "t8"), addu("t2", "t2", "t7")]
    # size: REC + count · 0x30
    p += [sll("t7", "t3", 5), sll("t6", "t3", 4), addu("t6", "t6", "t7"), addiu("at", "t6", REC), sw("at", s + 0x10, "t4"),
          *li("t5", scratch_of(tag))]
    p += [sw("t2", s + 0x14, "t4"), sw("t3", s + 0x18, "t4")]
    p += record(tag, "at", False)
    p += [lw("t2", s + 0x14, "t4"), lw("t3", s + 0x18, "t4"), sll("t6", "t3", 3), sll("t3", "t3", 2), addu("t6", "t6", "t3"),
          br(4, "t6", "zero", "nopath"), 0, *li("t5", scratch_of(tag) + REC)]
    p += copyn("t2", "t6", 0) + ["nopath"]
    # the stack quad again, last: a vsync interrupt during the copies above writes below sp
    p += [*li("t5", scratch_of(tag)), addiu("t6", "sp", -0x20)] + copy("t6", 4, 0x730)
    p += [lw(r, s + 4 + 4 * k, "t4") for k, r in enumerate(ARGS)]
    p += [*li("ra", exit_at(tag)), first, second, j(HOOKS[tag] + 8), 0]
    p += ["bad", sw("a0", D + 0x20, "t4"), sw("ra", D + 0x24, "t4"), sw("a1", D + 0x28, "t4"), sw("sp", D + 0x2c, "t4"),
          lw("t6", D + 0x30, "t4"), addiu("t6", "t6", 1), sw("t6", D + 0x30, "t4"), first, second, j(HOOKS[tag] + 8), 0]
    return p


def leave(tag):
    scratch, s = scratch_of(tag), save(tag) & 0xffff
    p = [lui("t4", DATA >> 16), sw("zero", D + 0x34 + 4 * tag, "t4")]
    # room for the entry, the exit and its path copy? else count a drop
    p += [lw("t5", PTR & 0xffff, "t4"), *li("t6", END - 0x8000), sltu("t6", "t5", "t6"), br(5, "t6", "zero", "room"), 0,
          lw("t6", D + 0x18, "t4"), addiu("t6", "t6", 1), sw("t6", D + 0x18, "t4"), br(4, "zero", "zero", "done"), 0, "room"]
    p += [lw("at", s + 0x10, "t4"), *li("t2", scratch), srl("t3", "at", 2)]
    p += copyn("t2", "t3", 0) + [addu("t5", "t5", "at")]
    # exit size: REC + ai+0x3c · 0x30 (0..MAXPATH)
    p += [lw("t6", s + 4, "t4"), lw("t3", 0x3c, "t6"), slt("t9", "t3", "zero"), br(4, "t9", "zero", "pos"), 0, addiu("t3", "zero", 0), "pos",
          addiu("t9", "zero", MAXPATH + 1), slt("t9", "t3", "t9"), br(5, "t9", "zero", "fits"), 0, addiu("t3", "zero", MAXPATH), "fits",
          sw("t3", s + 0x18, "t4"), sll("t7", "t3", 5), sll("t6", "t3", 4), addu("t6", "t6", "t7"), addiu("at", "t6", REC)]
    p += record(tag, "at", True)
    p += [lw("t3", s + 0x18, "t4"), sll("t6", "t3", 3), sll("t3", "t3", 2), addu("t6", "t6", "t3"),
          br(4, "t6", "zero", "nopath"), 0, addiu("t5", "t5", REC), *li("t2", CACHE)] + copyn("t2", "t6", 0) + [addiu("t5", "t5", -REC), "nopath"]
    p += [addu("t5", "t5", "at"), sw("t5", PTR & 0xffff, "t4"), "done", lw("ra", s, "t4"), jr("ra"), 0]
    return p


def counter(first, second):
    return [lui("t4", DATA >> 16), *li("t5", MT), br(5, "a0", "t5", "skip"), 0,
            lw("t6", CNT & 0xffff, "t4"), br(5, "t6", "zero", "inc"), 0, *li("t5", SNAP)] + copy("a0", 0x9c8 // 4, 0) + [
            "inc", lw("t6", CNT & 0xffff, "t4"), addiu("t6", "t6", 1), sw("t6", CNT & 0xffff, "t4"),
            "skip", first, second, j(DRAW + 8), 0]


slot, want, out = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
tags = [int(t) for t in sys.argv[4].split(",")] if len(sys.argv) > 4 else list(HOOKS)
p = Pine()
p.load_state(slot)
time.sleep(1)  # the load lands late: a patch written before it is overwritten by the state's own RAM
v0 = p.read32(VSYNC)
while p.read32(VSYNC) - v0 < 5: time.sleep(0.05)
gm0 = p.read32(GM_PTR)
installed = []


def patch(at, stub, build):
    a, b = p.read32(at), p.read32(at + 4)
    words = assemble(build(a, b))
    assert len(words) * 4 <= 0x1000, hex(at)
    for n, w in enumerate(words): p.write32(stub + 4 * n, w)
    p.write32(at, j(stub))
    p.write32(at + 4, 0)
    installed.append((at, a, b))


def drain():
    end = p.read32(PTR)
    size = (end - BUF + 7) & ~7  # in 0x8000 chunks: one PINE batch for a big buffer fails
    data = b"".join(p.read_block(a, min(0x8000, BUF + size - a)) for a in range(BUF, BUF + size, 0x8000))[: end - BUF]
    p.write32(PTR, BUF)
    return data


p.pause()  # patch whole: a call between the jump and its delay slot would run half a hook
p.write32(PTR, BUF)
for k in range(1, 0x80): p.write32(DATA + 4 * k, 0)
for tag in tags:
    words = assemble(leave(tag))
    assert len(words) * 4 <= 0x1000
    for n, w in enumerate(words): p.write32(exit_at(tag) + 4 * n, w)
patch(DRAW, CODE, counter)
for tag in tags:
    patch(HOOKS[tag], CODE + 0x2000 * tag, lambda a, b, tag=tag: entry(tag, a, b))
# HST_AI=k:row:level[,...]: player k's AI (player +0x80) takes Japanese table row `row` (+0xc) and level byte +0x10
for spec in filter(None, os.environ.get("HST_AI", "").split(",")):
    k, row, level = map(int, spec.split(":"))
    ai = p.read32(p.read32(gm0 + 0xa8 + 4 * k) + 0x80)
    assert ai, f"player {k} has no AI object"
    p.write32(ai + 0xc, TABLE + row * ROW)
    p.write32(ai + 0x10, p.read32(ai + 0x10) & ~0xff | level)
p.resume()
v0 = p.read32(VSYNC)
chunks = []
try:
    while p.read32(VSYNC) - v0 < want and p.read32(GM_PTR) == gm0:
        time.sleep(0.1)
        if p.read32(PTR) > BUF + (END - BUF) // 3:
            p.pause()
            chunks.append(drain())
            p.resume()
finally:
    p.pause()
    for at, a, b in reversed(installed):
        p.write32(at + 4, b)
        p.write32(at, a)
    p.resume()
time.sleep(0.2)
chunks.append(drain())
data = b"".join(chunks)
open(out, "wb").write(b"AIRL" + bytes(4) + p.read_block(SNAP, 0x9c8) + data)
print("unhooked calls (last a0 ra a1 sp, count, busy):", [hex(p.read32(DATA + 0x20 + 4 * k)) for k in range(8)])
print("dropped", p.read32(DATA + 0x18), "done", len(data), "bytes over", p.read32(VSYNC) - v0, "frames, draws", p.read32(CNT))
