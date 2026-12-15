#!/usr/bin/env python3
"""Capture game state every frame while PCSX2 plays an input recording (Tools → Input Recording → Play).
Usage: record_p2m2.py <state.p2s | slot> <out.bin> <frames>. With a .p2s: start it first, then start playback; it
arms on that state's load (vsync counter jumps). With a slot number it loads the state itself (bot games: slot 5).
Writes `frames` samples. It polls the running game (a PCSX2 copy runs at 1x; the user's own PCSX2
slowed: NominalScalar 0.5 or 0.25), taking a sample only when the match is between updates (T160, below) and two
reads in a row are identical; a frame it can't sample that way is skipped and logged (a gap the tests step over).
Between updates: the game steps the match just *before* the frame clock ticks (every release; the Japanese one
often late enough to land inside the read), and PINE reads while the game runs, so two equal reads can both fall in
a pause inside an update. So a read counts only if the match object's update walk is at rest before and after it
and its update count didn't move, and the count is the one this frame should have: the count minus the vsync stays
constant frame to frame, except on a frame read after the next update already ran (one ahead) or before this one
ran (one behind). Each frame is judged against the most common offset of the frames around it (a window of
WINDOW), so a lasting shift (a pause in the count) costs only the frames around it.
Sample = u32 vsync counter + the regions in REGIONS order (fixed size; layout in README of the P0 journal), then
the live ball *(gm+0x88) and the rally block 0x3165f0 (not in round1.bin, which predates them).
Any release in rec.DISCS (US, European 50 Hz): it reads the running disc's serial and records the same layout from
that program's addresses."""
import collections, struct, sys, time, zipfile
from pine import Pine
from rec import match_regions, disc

p, out, want = Pine(step=True), open(sys.argv[2], "wb"), int(sys.argv[3])
d = disc(p)
VSYNC, GM_PTR = d["vsync"], d["globals"]
regions = lambda p: match_regions(p, d)  # the sample layout, shared with tools/play_p2m2.py
if sys.argv[1].isdigit():
    last = p.read32(VSYNC)
    p.load_state(int(sys.argv[1]))
    time.sleep(0.3)
    start = p.read32(VSYNC)
else:
    start = struct.unpack_from("<I", zipfile.ZipFile(sys.argv[1]).read("eeMemory.bin"), VSYNC)[0]
    last = p.read32(VSYNC)
# the match object's update walk: its cursor rests on the object's own list head between updates, and its count of
# updates goes up by one as each update starts (T160 journal: the same in the US and Japanese programs)
CURSOR, HEAD, COUNT = 0x18, 0x10, 0x50
WINDOW = 31


def quiet_sample(p, gm, r, v):
    """(sample, update count) for frame v read while the match is between updates, or None if the frame ticks first."""
    words = [VSYNC, gm + CURSOR, gm + COUNT]
    while True:
        v0, cur0, c0 = p.read_words(words)
        if v0 != v: return None
        if cur0 != gm + HEAD: continue  # an update is running: wait for it to finish
        a, b = p.read_regions(r), p.read_regions(r)
        v1, cur1, c1 = p.read_words(words)
        if v1 != v: return None
        if cur1 == gm + HEAD and c1 == c0 and a == b: return a, c0


pending = collections.deque()  # (vsync, sample, update count − vsync) not judged yet
judged = collections.deque(maxlen=WINDOW // 2)  # the offsets of the frames judged last
skipped = collections.Counter()


def flush(final=False):
    """Judge and write the oldest pending frames once WINDOW // 2 later ones are in (all of them when `final`):
    each against the most common offset of the WINDOW frames around it."""
    global n
    while pending and n < want and (final or len(pending) > WINDOW // 2):
        around = list(judged) + [o for _, _, o in list(pending)[:WINDOW // 2 + 1]]
        mode = collections.Counter(around).most_common(1)[0][0]
        v, a, off = pending.popleft()
        judged.append(off)
        if off != mode:
            d = (off - mode + 0x80000000) % 0x100000000 - 0x80000000
            skipped["ahead" if d > 0 else "behind"] += 1
            print(f"missed frame {v} (read {abs(d)} update(s) {'ahead of' if d > 0 else 'behind'} its vsync)", flush=True)
            continue
        out.write(struct.pack("<I", v) + a)
        n += 1
        if n % 600 == 0: print(n, flush=True)


print("waiting for vsync", start, flush=True)
n, armed = 0, False
while n < want:
    v = p.next_frame(last)
    if not armed:
        armed = abs(v - last) > 2 and start <= v <= start + 2
        if not armed:
            last = v
            continue
        print("armed at vsync", v, flush=True)
    elif v != last + 1:
        print(f"missed frames {last + 1}..{v - 1}", flush=True)
    last = v
    gm, r = regions(p)
    q = quiet_sample(p, gm, r, v)
    if p.read32(GM_PTR) != gm:
        flush(True)
        sys.exit(f"match object gone at vsync {v} (match over), {n} samples")
    if q is None:
        print(f"missed frame {v} (it ticked mid-read)", flush=True)
        continue
    pending.append((v, q[0], (q[1] - v) & 0xffffffff))
    flush()
flush(True)
print("done", n, "| skipped one update ahead/behind:", dict(skipped))
