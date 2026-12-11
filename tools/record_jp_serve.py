#!/usr/bin/env python3
"""record_ai_serve.py for the Japanese release (SCPS-15113, B1106): the singles kind lock, the singles and doubles
serve choices and the serve contact pick from a save-state load, in the same file format, so ai_serve.rs reads both.
Boot it as record_jp.py says. Usage: record_jp_serve.py <slot> <frames> <out.bin>, from a singles or a doubles state
(fixtures/b1122/jp-bot-doubles.p2s: both serve states are hooked); HST_AI and HST_SERVE_ERROR as below (the Japanese
table: its records are 0x110 bytes at 0x319600).

The Japanese addresses: the hooked routines found by matching the US ones' instructions with immediates and jump
targets masked (one exact match each): generator draw 0x19e730, kind lock 0x364820, singles serve state 0x3ca720,
contact pick 0x360760, doubles serve state 0x3d0550 (B1122: its player and globals reads move as the singles one's).
The AI generator, globals and ball path sit 0x1900 above the US ones, the rally block 0x2140 above. The player record
(record_jp.py): +0x12b0.. as in the US; the US +0x3d60.. and +0x3ec0.. sit 0x290 lower, +0x3f90.. 0x2a0 lower; the
TParam copy's serve heights (*(AI+8)) 0x30 lower. The singles AI object is laid out as the US one. The record
offsets stay the US ones.

The US tool's notes:

Patches the running game like record_ai_aim.py: the first two instructions of each hooked function jump to a stub
in free RAM that snapshots its arguments and the AI at entry, swaps the return address for an exit stub, and on
return appends (entry snapshot, exit record) to a buffer when the call is worth keeping. A counter hook on the
game's generator (0x19f5c0 with the AI's MT at 0x427130) counts draws and copies the generator's block (state,
index at +0x9c4) at its first draw, so a record carries only the draw count: the generator before the call is that
block advanced by the count. The patches are removed at the end.

Hooks (tag): 1 kind lock 0x364100 (singles; ai, stick*, button*) — kept when it draws or the player's +0x3ec4 is 1;
2 singles serve state 0x3c8f10 and 3 doubles 0x3cee70 (ai, stick*, button*) — kept when it draws, the AI's state
byte +0x55 changes or +0x3ec4 is 1; 4 serve contact pick 0x360010 (ai, toss, quick, *frame) — kept when it returns
0 (the press), with the ball path.

File: b"AISV", u32 0, the generator block at the first draw (0x9c8 bytes), then records. Record: u32 tag (exit
|0x100), u32 size, u32 vsync, u32 draws so far; at 0x10 a0..a3; 0x20 v0 (exit); 0x24 *a1 (4 words; hooks 1-3);
0x34 *a2 (hooks 1-3); 0x38 *a3 (hook 4); 0x40 the AI (0x280); player (*(ai+4)) 0x2c0 +0x12b0..+0x12c0, 0x2d0
+0x3d60..+0x3d80, 0x2f0 +0x3ec0..+0x3ed0, 0x300 +0x3f90..+0x3fa0; 0x310 globals 0x423048..0x423068; 0x330
0x316600..0x316610; 0x340 reach block (*(ai+8)) +0xf0..+0x110; 0x360 the player's hand byte. Hook 4's entry: 0x380
the path at 0x424e90 (0x60 steps of 0x30)."""
import os, struct, sys, time
from pine import Pine
from rec import R, i, lw, lbu, sw, lui, addiu, ori, j, jr, li, br, assemble

VSYNC, GM_PTR, MT = 0x1d7b80, 0x424880, 0x428a30
TABLE, ROW = 0x319600, 0x110
DRAW = 0x19e730
CODE, DATA, SNAP, SCRATCH, BUF, END = 0x1e00000, 0x1e07000, 0x1e08000, 0x1e10000, 0x1e20000, 0x1f80000
PTR, CNT = DATA, DATA + 4
REC, PATH = 0x380, 0x1200
# tag: (address, deref a1/a2/a3, keep mask: 1 draws, 2 returns 0, 4 player +0x3ec4 == 1, 8 state byte changed, path)
HOOKS = {1: (0x364820, "12", 1 | 4, False), 2: (0x3ca720, "12", 1 | 4 | 8, False), 3: (0x3d0550, "12", 1 | 4 | 8, False),
         4: (0x360760, "3", 2, True)}
GOING = 0x3c34   # the player's +0x3ec4 (US)


def copy(src, n, at):
    """n words from register src to the record's +at (t1 the record); uses t2..t5."""
    lbl = f"c{copy.n}"
    copy.n += 1
    return [addiu("t2", src, 0), addiu("t3", "t1", at), addiu("t4", "zero", n), lbl,
            lw("t5", 0, "t2"), sw("t5", 0, "t3"), addiu("t2", "t2", 4), addiu("t3", "t3", 4), addiu("t4", "t4", -1),
            br(5, "t4", "zero", lbl), 0]
copy.n = 0


def save(tag): return DATA + 0x10 + 0x20 * tag  # ra, a0, a1, a2, a3


def record(tag, size, exit):
    """Build a record into t1 from the saved arguments; uses t0, t2..t7."""
    s = save(tag) & 0xffff
    addr, deref, _, _ = HOOKS[tag]
    p = [addiu("t2", "zero", tag | (0x100 if exit else 0)), sw("t2", 0, "t1"), addiu("t2", "zero", size), sw("t2", 4, "t1"),
         *li("t2", VSYNC), lw("t2", 0, "t2"), sw("t2", 8, "t1"), lui("t0", DATA >> 16), lw("t2", CNT & 0xffff, "t0"),
         sw("t2", 12, "t1")]
    for k in range(4):
        p += [lw("t2", s + 4 + 4 * k, "t0"), sw("t2", 0x10 + 4 * k, "t1")]
    p += [sw("v0" if exit else "zero", 0x20, "t1")]
    if "1" in deref: p += [lw("t7", s + 8, "t0")] + copy("t7", 4, 0x24)
    if "2" in deref: p += [lw("t7", s + 12, "t0"), lw("t2", 0, "t7"), sw("t2", 0x34, "t1")]
    if "3" in deref: p += [lw("t7", s + 16, "t0"), lw("t2", 0, "t7"), sw("t2", 0x38, "t1")]
    p += [lw("t6", s + 4, "t0")] + copy("t6", 0xa0, 0x40)
    p += [lw("t6", 4, "t6")]  # the player
    for off, n, at in [(0x12b0, 4, 0x2c0), (0x3d60 - 0x290, 8, 0x2d0), (0x3ec0 - 0x290, 4, 0x2f0), (0x3f90 - 0x2a0, 4, 0x300)]:
        p += [addiu("t7", "t6", off)] + copy("t7", n, at)
    p += [lw("t7", 0x54, "t6"), lw("t7", 0, "t7"), lw("t7", 0, "t7"), lbu("t2", 0x135, "t7"), sw("t2", 0x360, "t1")]
    p += li("t7", 0x423048 + 0x1900) + copy("t7", 8, 0x310) + li("t7", 0x316600 + 0x2140) + copy("t7", 4, 0x330)
    p += [lui("t0", DATA >> 16), lw("t6", s + 4, "t0"), lw("t7", 8, "t6"), addiu("t7", "t7", 0xf0 - 0x30)] + copy("t7", 8, 0x340)
    if HOOKS[tag][3] and not exit: p += li("t7", 0x424e90 + 0x1900) + copy("t7", PATH // 4, REC)
    return p


def entry(tag, first, second):
    addr = HOOKS[tag][0]
    size = REC + (PATH if HOOKS[tag][3] else 0)
    s = save(tag) & 0xffff
    p = [lui("t0", DATA >> 16), sw("ra", s, "t0"), sw("a0", s + 4, "t0"), sw("a1", s + 8, "t0"), sw("a2", s + 12, "t0"),
         sw("a3", s + 16, "t0"), *li("t1", SCRATCH + 0x2000 * tag)] + record(tag, size, False)
    p += [*li("ra", exit_at(tag)), first, second, j(addr + 8), 0]
    return p


def exit_at(tag): return CODE + 0x1000 * tag + 0x800


def leave(tag):
    _, _, mask, path = HOOKS[tag]
    size = REC + (PATH if path else 0)
    scratch, s = SCRATCH + 0x2000 * tag, save(tag) & 0xffff
    p = [addiu("t7", "zero", 0)]  # keep
    if mask & 1:
        p += [lui("t0", DATA >> 16), lw("t2", CNT & 0xffff, "t0"), *li("t3", scratch), lw("t3", 12, "t3"),
              br(4, "t2", "t3", "d1"), 0, addiu("t7", "zero", 1), "d1"]
    if mask & 2:
        p += [br(5, "v0", "zero", "d2"), 0, addiu("t7", "zero", 1), "d2"]
    if mask & 4:
        p += [lui("t0", DATA >> 16), lw("t6", s + 4, "t0"), lw("t6", 4, "t6"), lw("t2", GOING, "t6"),
              addiu("t3", "zero", 1), br(5, "t2", "t3", "d4"), 0, addiu("t7", "zero", 1), "d4"]
    if mask & 8:
        p += [lui("t0", DATA >> 16), lw("t6", s + 4, "t0"), lbu("t2", 0x55, "t6"), *li("t3", scratch),
              lbu("t3", 0x40 + 0x55, "t3"), br(4, "t2", "t3", "d8"), 0, addiu("t7", "zero", 1), "d8"]
    p += [br(4, "t7", "zero", "done"), 0, lui("t0", DATA >> 16), lw("t1", PTR & 0xffff, "t0"), *li("t6", scratch)]
    p += copy("t6", size // 4, 0) + [addiu("t1", "t1", size)] + record(tag, REC, True)
    p += [lui("t0", DATA >> 16), addiu("t1", "t1", REC), sw("t1", PTR & 0xffff, "t0"), "done",
          lui("t0", DATA >> 16), lw("ra", s, "t0"), jr("ra"), 0]
    return p


def counter(first, second):
    return [lui("t0", DATA >> 16), *li("t1", MT), br(5, "a0", "t1", "skip"), 0,
            lw("t2", CNT & 0xffff, "t0"), br(5, "t2", "zero", "inc"), 0,
            addiu("t6", "a0", 0), *li("t1", SNAP)] + copy("t6", 0x9c8 // 4, 0) + [
            "inc", lui("t0", DATA >> 16), lw("t2", CNT & 0xffff, "t0"), addiu("t2", "t2", 1), sw("t2", CNT & 0xffff, "t0"),
            "skip", first, second, j(DRAW + 8), 0]


slot, want, out = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
p = Pine()  # the hooks log every frame themselves: any speed, no lock-step
p.load_state(slot)
# the load lands late: patches written before it are overwritten by the state's own RAM and the clock jumps (B1122)
time.sleep(1)
t0 = p.read32(VSYNC)
while p.read32(VSYNC) - t0 < 5: time.sleep(0.05)
gm0 = p.read32(GM_PTR)
installed = []
# HST_AI=k:row:level[,...] (P116, as record_ai_rally.py): player k's AI takes table row `row` and level byte, e.g. a
# singles row with a net dash rate so its serve aims dash in
for spec in filter(None, os.environ.get("HST_AI", "").split(",")):
    k, row, level = map(int, spec.split(":"))
    ai = p.read32(p.read32(gm0 + 0xa8 + 4 * k) + 0x80)
    assert ai, f"player {k} has no AI object"
    p.write32(ai + 0xc, TABLE + row * ROW)
    p.write32(ai + 0x10, p.read32(ai + 0x10) & ~0xff | level)
# HST_SERVE_ERROR=<frames> (P116): every CPU's table row gets this serve timing error (+0x14), so its serves go
# astray and second serves come; the hooked calls don't read it, so a replay against the disc table stays valid
if "HST_SERVE_ERROR" in os.environ:
    for k in range(4):
        pl = p.read32(gm0 + 0xa8 + 4 * k)
        ai = pl and p.read32(pl + 0x80)
        if ai: p.write32(p.read32(ai + 0xc) + 0x14, int(os.environ["HST_SERVE_ERROR"]))


def patch(at, stub, build):
    a, b = p.read32(at), p.read32(at + 4)
    words = assemble(build(a, b))
    assert len(words) * 4 <= 0x800, hex(at)
    for n, w in enumerate(words): p.write32(stub + 4 * n, w)
    # the jump first: until the nop lands its delay slot runs the second instruction twice, which is harmless
    # (none of the replaced pairs writes what it reads)
    p.write32(at, j(stub))
    p.write32(at + 4, 0)
    installed.append((at, a, b))


p.write32(PTR, BUF)
p.write32(CNT, 0)
for tag in HOOKS:
    for n, w in enumerate(assemble(leave(tag))): p.write32(exit_at(tag) + 4 * n, w)
patch(DRAW, CODE, counter)
for tag, (at, *_rest) in HOOKS.items():
    patch(at, CODE + 0x1000 * tag, lambda a, b, tag=tag: entry(tag, a, b))
v0 = p.read32(VSYNC)
try:
    while (now := p.read32(VSYNC)) >= v0 and now - v0 < want and p.read32(PTR) < END - 0x40000 and p.read32(GM_PTR) == gm0:
        time.sleep(0.5)
    if now < v0:
        sys.exit("the frame clock went back: the state load landed after the patches, re-run")
finally:
    for at, a, b in reversed(installed):
        p.write32(at + 4, b)
        p.write32(at, a)
time.sleep(0.2)
end = p.read32(PTR)
size = (end - BUF + 7) & ~7  # in chunks: one PINE batch for a big buffer fails
data = b"".join(p.read_block(a, min(0x8000, BUF + size - a)) for a in range(BUF, BUF + size, 0x8000))[: end - BUF]
open(out, "wb").write(b"AISV" + bytes(4) + p.read_block(SNAP, 0x9c8) + data)
print("done", end - BUF, "bytes over", p.read32(VSYNC) - v0, "frames, draws", p.read32(CNT))
