# B991 — replay bounce debris, bit-exact against the original

Checks the replay bounce debris that B984 ported from the spec. B984 left its blade size, spins, motion, ageing and
clod pool unchecked against the original. This entry records them and fixes the one that was wrong.

## What changed

- **Replay grass blades were the wrong size.**
  - B984 picked the size as `lo + (hi−lo)·u` over the blade row's range (0.2..0.3).
  - The original sizes a blade the way it sizes a clod: `(lo + (1−u)·(hi−lo)) / 2`. That is a half-width, picked from
    the top of the range down.
  - Fixed in `crates/hst-sim/src/effect.rs`, `throw_blades`. Blades are now half as big as before (half-width 0.1..0.15).
  - The renderer (`hst-base` effects) already draws a blade as ± matrix row × size, which is a half-extent. No draw
    change was needed.
- **Everything else B984 ported from the spec was already exact.** Checked against the recordings:
  - the five sound-generator draws per blade, and their order;
  - the three `rand()` spins, taken after the lens flare's 24 `rand()` draws that frame;
  - the cell, the matrix, the push from the ball's contact speed, the offsets;
  - wind drift at half strength, sink 0.0005 a frame, shrink 0.95, no speed decay (decay 1.0);
  - the clay clods' throw, flight, fall, shrink and landing.
- **Unit test** `a_replay_bounce_throws_the_courts_clods_or_blades` now expects the half-width size.
- **New tests** in `crates/hst-sim/tests/bounce_debris.rs`:
  - `a_replay_bounce_throws_the_games_grass_blades`
  - `a_replay_bounce_throws_the_games_clay_clods`
  - Both use a shared helper, `replay_bounce`. They drive `BounceBits` over a recording of the original, frame by frame.
    They compare all 30 bits' alive flag, matrix, speed, size, cell and (blades) spins bit for bit. They also compare
    the sound generator and the `rand()` state after the throw.
- **New recorder** `research/b991_replay_debris.py`. It puts slot 5's bot doubles on grass and forces the first point's
  instant replay. A `dirt` argument forces the court's clay flag, so the replay throws clods.

## Recordings

- **Fixtures:** `fixtures/b991/replay_grass.bin` (from `context/b991/run2-grass.bin`) and
  `fixtures/b991/replay_clay.bin` (from `context/b991/run3-dirt.bin`). Each is 360 frames from the replay's start
  (vsync 8540).
- **Where the pool is.** The bounce debris object is a child of the character-effect manager (manager +0x730). Its
  +0x60 points at the pool that a first bounce fills. That pool holds 30 entries of 0x90 bytes:
  - alive at +0, matrix at +0x10, speed at +0x50, size at +0x60, cell at +0x64, spins at +0x70, colour at +0x80.
  - This is the same shape as our `foot::Bit`.
  - +0x64 points at a second pool.
  - Found by scanning an EE RAM dump for 30 entries at stride 0x90, each with a matrix (w column 0, 1.0 in the last
    row) and nearly equal positions.
- **Wind.** The weather's wind is at the weather block +0x1a20. Here it reads (−0.0236, 0, 0.0236). The ball's +0x240
  vector is zero in this match, so it is not the wind that the blades drift with.

## Findings in the original

- **Fast-forward throws.** The replay's fast-forward phase (vsync ~8541–8581, about 500 `rand()` draws a frame) already
  throws and ages blades in that same pool several times.
- **The visible replay's first bounce** is vsync 8672. It takes 114 `rand()` draws (24 flare + 90 spins) and 150
  sound-generator draws.
- **Gaps with no game tick.** Vsyncs 8584–8652 (a cut between the fast-forward and the replay) mostly have no game
  tick at all, so no `rand()` draws.
- **Two more gaps.** Vsyncs 8764–8766 and 8884–8886 have no game tick: no flare draws, and the pool is unchanged. At
  8767 the recording catches up with two ticks (48 flare draws). The same happens in every recording, so it comes from
  the game, not the recorder. The test ticks the port once per 24 flare draws.
- **Ageing stops after the replay.** After the replay ends (vsync ~8887) the pool stops ageing, even though its blades
  are still marked alive.
- **What lands during the replay.** Grass blades never land in the replay: they start about 0.24 above the court and
  sink 0.0005 a frame. So a blade's death is not in the recording. The clods land between vsync 8685 and 8705, so a
  clod's death is.

## Reproduced

Yes. On main's code the new grass test fails at the throw (vsync 8672). Every value matches except the size: port
0.22967, game 0.12267. The output is saved in `context/b991/before.txt`.

The first run also had x and z off, because that first test fed the wrong wind. With the weather's wind, only the size
differs.

After the fix:
- `tools/check.sh -p hst-sim --test bounce_debris` passes 3 tests (the smash one plus the two new ones);
- `tools/check.sh -p hst-sim bounce` passes 11;
- `tools/check.sh -p hst-sim replay` passes 9.

## Not verified / not 1:1

- **Blade death.** A blade reaching the court is not in any recording, because blades outlive the replay. The rule
  (y ≥ 0 or size < 0) comes from the spec.
- **Ageing after the replay ends.** The original freezes the pool. The port's behaviour there is not compared. This is
  presentation after the replay, not gameplay.
- **Fast-forward throws.** Not compared, because the port does not fast-forward the replay the same way.
- **Rain and the smaller smash burst.** Rain (no blades unless a smash burst shows) and the 0.5 smaller smash burst on
  far replay cameras were not recorded. The slot-5 match is dry, and its first point has no smash. The far-camera set
  is B990.
- **Clay.** Only court 10 (grass) with the clay flag forced was recorded. No real clay court was recorded.
- **Looks.** No side-by-side screenshot of the blades against the original.
