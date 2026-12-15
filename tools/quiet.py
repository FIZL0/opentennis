"""Quiet frame sampling for the per-frame recorders (record_effects/sparks/flight/trails/bounce), after T160's
record_p2m2.py: a read counts only while the match object's update walk is at rest (before and after it), its update
count didn't move, the vsync didn't tick and two reads agree. Each frame's update count minus its vsync is then judged
against the most common offset of the WINDOW frames around it; a frame read an update ahead or behind is dropped and
logged. Under host load PCSX2 runs two game updates in one frame period, or none (catch-up), which the bare
two-reads-agree check let through as torn or doubled frames."""
import collections, struct

# the match object's update walk: its cursor rests on its own list head between updates; its count goes up by one
# as each update starts (T160 journal; the same layout on every release)
CURSOR, HEAD, COUNT = 0x18, 0x10, 0x50
WINDOW = 31


class Quiet:
    def __init__(self, p, vsync, gm, out, pad=4):
        """`out` gets struct u32 vsync (padded to `pad` bytes) + the sample for each frame kept."""
        self.p, self.vsync, self.gm, self.out, self.pad = p, vsync, gm, out, pad
        self.pending, self.judged = collections.deque(), collections.deque(maxlen=WINDOW // 2)
        self.n, self.skipped, self.want = 0, collections.Counter(), None

    def sample(self, v, read):
        """`read()` (the sample's bytes) for frame v while the match is between updates; False if the frame ticks
        first (logged), else queued."""
        p, gm, words = self.p, self.gm, [self.vsync, self.gm + CURSOR, self.gm + COUNT]
        while True:
            v0, cur0, c0 = p.read_words(words)
            if v0 != v: break
            if cur0 != gm + HEAD: continue  # an update is running: wait for it to finish
            a, b = read(), read()
            v1, cur1, c1 = p.read_words(words)
            if v1 != v: break
            if cur1 == gm + HEAD and c1 == c0 and a == b:
                self.pending.append((v, a, (c0 - v) & 0xffffffff))
                self.flush()
                return True
        print(f"missed frame {v} (it ticked mid-read)", flush=True)
        return False

    def flush(self, final=False):
        """Judge and write the oldest pending frames once WINDOW // 2 later ones are in (all when `final`)."""
        while self.pending and (self.want is None or self.n < self.want) and (final or len(self.pending) > WINDOW // 2):
            around = list(self.judged) + [o for _, _, o in list(self.pending)[:WINDOW // 2 + 1]]
            mode = collections.Counter(around).most_common(1)[0][0]
            v, a, off = self.pending.popleft()
            self.judged.append(off)
            if off != mode:
                d = (off - mode + 0x80000000) % 0x100000000 - 0x80000000
                self.skipped["ahead" if d > 0 else "behind"] += 1
                print(f"missed frame {v} (read {abs(d)} update(s) {'ahead of' if d > 0 else 'behind'} its vsync)", flush=True)
                continue
            self.out.write(struct.pack("<I", v) + bytes(self.pad - 4) + a)
            self.n += 1
            if self.n % 1200 == 0: print(self.n, flush=True)

    def run(self, want, read):
        """Record `want` frames of `read()` from the next vsync on."""
        self.want, last = want, self.p.read32(self.vsync)
        while self.n < want:
            v = self.p.next_frame(last)
            if v != last + 1:
                print(f"missed frames {last + 1}..{v - 1}", flush=True)
            last = v
            self.sample(v, read)
        self.flush(True)
        print("done", self.n, "| skipped one update ahead/behind:", dict(self.skipped))
