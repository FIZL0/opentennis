# B1130: European smash clods at 50 Hz

## Task

B1126 checked the European smash crater, its dust and the wet-court spray at 50 Hz (SCES-54535). It did not check the smash clods: the bounce debris from B680, thrown when a smash lands. `record_bounce` did not capture the clod object, so the clods were left unchecked on EU.

This task records the clods on the European disc and checks them against the port bit for bit.

## Method

Black-box only. The recording came from PCSX2 copy 2, running pcsx2-qt v2.9.179 (`HST_PCSX2_BIN=pcsx2-qt`). Copy 3's B1126 state would not load in v2.9.52, so the B1126 smash state (`fixtures/m169/eu-bot-late.p2s`, scratch state 8 of copy 3) was copied into copy 2's slot 8.

`tools/record_bounce.py` got `BOUNCE_CLODS=1`. It appends two things to each frame's record:

- the sound manager's MT19937 state (0x9c8);
- the bounce debris object's four particle pools (0x1100 bytes each, contiguous). The debris object is at effects-manager +0x730, and the pools are its pointers at +0x60 to +0x6c. The third pool holds the smash clods.

Recordings, git-ignored, in `fixtures/b1130/`:

- `wet_clods_eu.bin`: `BOUNCE_RAIN=3 BOUNCE_LOBS=1,3 BOUNCE_CLODS=1 tools/record_bounce.py 8 300`
- `dry_clods_eu.bin`: the same, plus `BOUNCE_DRY=72950`

Both are court 6, 300 frames from vsync 72799. The smash lands at vsync 72965, when the crater starts. Thirty clods are thrown, and all of them have landed by vsync 72987, 22 frames later. The recorder skipped two frames, at 73023 and 73025, after the clods were gone.

## Test

`crates/hst-sim/tests/bounce_debris.rs`, test `a_european_smash_landing_throws_the_games_clods`, runs on both recordings. The game's crater flag tells the port which bounce is the smash. The test checks:

- one throw of 120 generator draws, leaving the generator in the game's state;
- every clod's alive flag, position, speed, size and cell, on every frame.

## Bug found and reproduced

Yes. On main's `effect.rs` the test fails at the throw frame, vsync 72965, on clod 0's vertical speed:

- port: -0.0278222
- game: -0.0268640

The output from that run is saved in `context/b1130/before.txt`.

The difference is 0.000958. That is 0.8 × (9.8/50² − 9.8/60²). The European program pulls the clods down at 9.8 m/s² over 50² frames², which is 0.00392 a frame before the row's fall, where the port uses 60². The clods' other steps (decay, shrink, landing test) stay per frame. The throw itself (speeds, sizes, cells, draws) is unchanged.

## Fix

- `crates/hst-sim/src/effect.rs`: `BounceBits` gets a `build` field and a `for_build` constructor. On the 50 Hz build the clods fall by 0.00392 a frame.
- `crates/hst-base/src/effects.rs`: `BallBounce::for_build` passes the build on, so the European game uses the 50 Hz fall.

After the fix both recordings pass bit for bit. With the 60 Hz constant put back, the test fails again, so it does check the constant. The 12 hst-sim bounce tests and the hst-base effects tests pass.

## Not verified / not 1:1

- The replay burst's clods (the first-bounce clods of an instant replay) age the same way and now use the same 50 Hz gravity, since the port shares the constant. There is no European replay recording, so this is unchecked on EU.
- The dive debris (a player's dive, `crates/hst-sim/src/foot.rs`) uses the 60 Hz clod gravity on every build. It was not recorded on EU. Filed as B1131.
- Only court 6 and one smash, wet and dry. The recordings are poked, as in B1126: lobs are forced, the weather schedule is written, and the court is dried mid-point for the dry case.
- The clods' drawing on the European build was not compared by eye against PCSX2. Only the sim positions are checked.

## Files

- `crates/hst-sim/src/effect.rs`: the `build` field and `for_build`, the 50 Hz clod fall.
- `crates/hst-base/src/effects.rs`: `BallBounce::for_build` passes the build on.
- `crates/hst-sim/tests/bounce_debris.rs`: the test `a_european_smash_landing_throws_the_games_clods`.
- `tools/record_bounce.py`: `BOUNCE_CLODS`, which appends the sound manager's MT state and the debris pools.
