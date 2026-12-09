# T54: the European generators test reads only the samples it needs

The merge's memory watch ended the hst-play test binary at 2.8 GB (see T49's journal). That figure covers the whole
binary, with the `fifty_hz` tests running in parallel, and this test was one of them.

## Findings

- Measured on its own (debug build, RSS sampled every 50 ms): it peaked at **1139 MB** in 1.3 s and passed.
- Nothing grows per tick. With `HST_M183A1_KEEP=6000`, RSS stays flat at about 1.15 GB for the whole run. The only
  per-tick lists are the kept generators (about 7.5 KB a tick) and the small shot probes.
- The peak was all fixture data loaded up front:
  - `eu-rng-full.bin` (271 MB) was read whole, then parsed into a second copy of the same size: about 36 000
    samples of three MT states each.
  - The test's 1190 ticks look up only the first ~1200 vsyncs of it.
  - `eu-bot-match.bin` (266 MB) was read once by the test and again inside `european_rngs`. Both copies were alive at
    the same time.

## Change

`crates/hst-play/src/play/fifty_hz.rs` has two new test helpers:

- `eu_match_vsyncs` reads the match recording, works out the start vsync and each tick's sample vsync, and drops the
  266 MB buffer before returning.
- `eu_rng_samples` reads the generator recording one sample at a time and keeps only the samples up to the last vsync
  the played ticks can look up. That is the largest sample vsync among the first `keep + 2` ticks, plus one.

The asserts are unchanged.

`european_rngs` used to read `eu-bot-match.bin` (266 MB) and only then wait for its turn on the European disc
(`EU_DISC`). In the merge gate, every European test waiting for that turn held its own copy, which fits the 2.8 GB
the memory watch saw. It now takes the turn first, so only one copy exists at a time. The US helper `us()` does the
same with `match_s05.bin` (220 MB); that is filed as a follow-up.

Result: the test now peaks at **382 MB** (down from 1139 MB), passes, and takes 0.63 s instead of 1.3 s. The memory
left is mostly the 266 MB read inside the shared `european_rngs`, which T51–T53 cover.

## Not verified / not 1:1

- No gameplay changed, so there was nothing to check against the original.
- The diagnostic "eu rng tick k: … at …" lines no longer find samples past the kept span. They now print `None` there,
  where before they gave a vsync from the long recording. This is output only; no assert reads it.
