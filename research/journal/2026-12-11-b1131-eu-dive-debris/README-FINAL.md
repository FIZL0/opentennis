# B1131: European dive debris at 50 Hz

## Task

B1130 found that the European disc (SCES-54535, 50 Hz) falls its smash clods at 9.8 / 50² a frame. The dive debris did not follow it. When a player dives in an instant replay, the dive throws clods on clay or grass blades on grass (`crates/hst-sim/src/foot.rs`). That code still used the 60 Hz fall on every build.

This task records the dive debris on the European disc and checks it against the port bit for bit.

## Method

Black-box only. `tools/record_foot.py` was US-only: it had hard-coded addresses. It now reads the addresses of the running release through `rec.disc`. Two boot-data addresses were found live on the European disc:

- The C library's reent pointer, whose rand() state sits at +0xa8, is 0x300 above the US address (0x1b83f0 on US). It was found by scanning RAM for the reent block's own internal pointers. The pointer sits at block +0x2f0 on both discs.
- The court table moves with the match globals, at +0x14e80. Court 6's row there equals the row in the US RAM dump.

`FOOT_DEBRIS` on a release with no known rand() address stops with an error. That is the Japanese disc, which is not recorded.

PCSX2 copy 1 ran pcsx2-qt v2.9.179 (`HST_PCSX2_BIN=pcsx2-qt`) for the European disc. The state is `fixtures/m169/eu-bot-late.p2s` (B1126's), already in copy 1's EU slot 8. Court 6 is a grass court. The clod recordings use `FOOT_DEBRIS=dirt`, which makes the court clay. The blade recordings use `FOOT_DEBRIS=grass`. A scratch script applied the same pokes and logged when debris groups appeared. The windows were then recorded with `FOOT_FROM`.

## Recordings

Git-ignored, in `fixtures/b1131/`. All are `tools/record_foot.py 8 <n> <out> extras`.

European disc:

- `dive_clods_eu.bin`: from vsync 78420, 80 frames, one dive.
- `dive_clods2_eu.bin`: from 83450, 200 frames, three dives, two groups up at once.
- `dive_clods3_eu.bin`: from 76820, 40 frames.
- `dive_clods4_eu.bin`: from 82300, 45 frames.
- `dive_blades_eu.bin`: from 73870, 40 frames, one dive.
- `dive_blades2_eu.bin`: from 80670, 70 frames, two dives.

US disc, from US slot 5 with `FOOT_DEBRIS=dirt`:

- `us_dive_14150.bin`, `us_dive_15230.bin`, `us_dive_18380.bin`, `us_dive_19560.bin`: 30 frames each.
- `us_dive_17010.bin`: 80 frames. It is not used by the test (see below).

## Test

`crates/hst-sim/tests/foot_debris_fifty.rs` has two tests.

- `a_european_dive_throws_the_games_debris` runs on the European tuning with `Build::Europe`. It checks, every frame, every clod or blade's alive flag, position, speed, size and cell. Blades also get orientation, spin and colour. Nine throws, about 5100 bit-frames. For the clod recordings it also asserts that the 60 Hz build does NOT match, so the test checks the constant.
- `a_us_dive_throws_the_games_clods` uses the same harness on the US disc, with four dives.

## Bug found and reproduced

Yes, in two parts.

First, the fall. On main's `foot.rs` the European test fails at vsync 78437, the throw frame. Clod 0's vertical speed is:

- port: -0.024822218
- game: -0.023863997

The difference is 0.000958. That is 0.8 × (9.8/50² − 9.8/60²), the same as B1130. The output is saved in `context/b1131/before.txt`.

Second, the sideways speed. Once the 50 Hz fall was in, the clods' sideways speeds were still 1 to 15 ulps off at the throw. The throw's way out is the dive's slide length times 0.3, computed as a double multiply rounded back to float.

The game's share is the float 0x3e999999, which is 0.3 cut to single precision (0.29999998). It is widened to double, multiplied, and rounded to nearest. Other variants each fit some throws and fail others: truncating the product, a single chopped multiply, or "nearest minus one ulp". Only the float share fits all six European throws.

The US disc has the same constant. The old US fixtures (`foot_s05g`, `foot_s05c`) hold only one dive, and its result is the same either way. The new US recordings separate the two: the true 0.3 fails `us_dive_14150` at vsync 14170, and the float share passes all four. So this fix applies to every build.

`context/b1131/after.txt` holds an intermediate run, with the gravity fixed and the share not yet.

## Fix

- `crates/hst-sim/src/foot.rs`: `Feet` gets a `build` field and a `Feet::for_build` constructor. On the 50 Hz build dive clods fall by 0.00392 a frame (`GRAVITY_FIFTY`). The throw uses `LUNGE_SHARE` = f32 0x3e999999 on all builds.
- `crates/hst-play/src/play/foot_fx.rs`: the per-point reset keeps the match's build, with `Feet::default().for_build(g.build)`.

Blades have no gravity. Their sink is unchanged at 50 Hz, and both blade recordings pass with no retiming.

Tests that pass: the six hst-sim foot tests, the lib foot test, the two new tests in `foot_debris_fifty.rs`, and the hst-play foot_fx test.

## Not verified / not 1:1

1. `us_dive_17010.bin` shows a US quirk that the test leaves out. One frame after a dive's throw (vsync 17030), the game fills a second group's 20 clods while its group count stays at 1. The hit event's dive flag also stays raised for several frames. The port throws a proper second group instead. This is not about 50 Hz. It is filed as B1132.
2. Only court 6 on the European disc, and the recordings are poked: the replays are forced and the court is made clay for the clods.
3. The debris drawing on the European build was not compared by eye with PCSX2. Only the sim state is checked.
4. The Japanese disc has no rand() address, so it was not recorded.
5. The live app's European match was not run. Only the sim and the reset wiring were checked, by test and compile.

## Files

- `crates/hst-sim/src/foot.rs`: the `build` field, `Feet::for_build`, the 50 Hz dive clod fall, and the shared throw share.
- `crates/hst-play/src/play/foot_fx.rs`: the per-point reset keeps the match's build.
- `crates/hst-sim/tests/foot_debris_fifty.rs`: `a_european_dive_throws_the_games_debris` and `a_us_dive_throws_the_games_clods`.
- `tools/record_foot.py`: reads the release's addresses through `rec.disc`; `FOOT_DEBRIS` selects the court's debris type.
- Follow-up: B1132, the US second-group quirk (`fixtures/b1131/us_dive_17010.bin`).
