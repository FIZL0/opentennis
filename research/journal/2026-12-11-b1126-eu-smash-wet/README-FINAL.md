# B1126: European smash landing and wet court at 50 Hz

## Task

B1117 retimed the effect models for the European disc (SCES-54535, 50 Hz). Their keys now run at 96 ticks a frame instead of 80, and the puffs and dust count whole frames. B1117's bot match had no smash and no rain, so the smash marker, the smash crater with its debris, and the wet-court spray were never checked at 50 Hz.

This task records those three on the European disc and checks them against the port bit for bit.

## Method

Black-box only. The recordings came from PCSX2 copy 3, from the European bot match states `fixtures/m169/eu-bot-start.p2s` and `fixtures/m169/eu-bot-late.p2s`.

Bot matches rarely smash, so the recorders got pokes:

- `tools/record_marker.py`: `MARKER_HUMANS=0,2` writes a character id into the marker object's receiver list (+0x190). That makes the smash-point search run for the CPU players. `MARKER_LOBS` forces those players' strokes to lobs by setting the stroke button (+0x3ee4) to 4 while a stroke is locked.
- `tools/record_bounce.py`:
  - `BOUNCE_LOBS` forces lobs.
  - `BOUNCE_RAIN=<weather>` writes the match's whole weather schedule (match object +0xd8, 65 bytes). Poking only the current weather byte does nothing: the court never gets wet. With the schedule written, the game's own weather change brings rain at the next point. The spray model (bounce object +0x54) is recorded as a third model.
  - `BOUNCE_DRY=<vsync>` dries the court every frame from that vsync on. It sets the run object's +0xa090 and the bounce object's wet flag (+0xd13) to 0, and its raises-dust flag (+0xd12) to 1. A smash hit in rain then lands as it would on a dry court.

Smash landing with a crater: scripted hunts of 45k to 50k frames found smash locks but none that landed. A probe from the late state, with rain and lobs, found player 2 locking a smash at vsync 72925, with the crater at 72965 to 73065. A state saved at 72700 then gave two cases:

- a wet smash, recorded with rain;
- a dry smash, with `BOUNCE_DRY=72950` set after the hit and before the landing.

Bounce object fields used (EU has the same layout as US):

- +0xd10: ring shown
- +0xd11: spray shown
- +0xd12: court raises dust (rain clears it)
- +0xd13: wet
- +0xd20: ring and spray matrix
- +0xe6c: crater live
- +0xe70: crater matrix (side, up, forward, position)
- +0xec0: the dust cloud, as a puff record (life +0, position +0x10, size +0x20, alpha +0x28)
- +0xf40: the dust cloud's drift direction
- +0xf50: its speed

The dust cloud lives 20 frames from y 0.1. Its size is 0.3 and grows 0.03 a frame. Its alpha is 128 and falls 6.4 a frame. These steps are whole frames, not retimed.

Fixtures, all git-ignored, in `fixtures/b1126/`:

- `marker_eu.bin`: 8000 frames
- `wet_eu.bin`: 20000 frames, court 6, heavy rain from the next point
- `wet_smash_eu.bin`: 900 frames
- `dry_smash_eu.bin`: 600 frames

`bounce_eu.bin` stays in `fixtures/b1117/`.

The test file is `crates/hst-sim/tests/effect_fifty.rs`.

## Results

Every kept frame matches bit for bit.

- `smash_marker_fifty`: the yellow smash marker, 15 showings over 951 frames. The morph clock reaches 78. The hold at its 87.5 end was never reached. Without `Effect::for_build` the test fails at frame 246, so the test does check the retime.
- `bounces_fifty` (B1117's data): 33 marks, 39 rings, 908 ring frames.
- `wet_court_fifty`: 118 marks, 115 sprays over 1433 frames, 141 wet puffs. On EU the spray morph clamps at 9.1667 and its fade runs to 12.5. At 60 Hz these are 11 and 15. Then the shown flag drops.
- `wet_smash_landing_fifty`: 1 crater over 58 frames. The morph runs to 33.33, which is 40 frames at 60 Hz. The doubled wet puff matches.
- `dry_smash_landing_fifty`: the crater matrix and 58 crater frames. The dust cloud's 20 frames match, with its position, size, alpha, drift and speed.

The whole hst-sim suite passes: 361 tests. The hst-base effect tests and the hst-play bounce test pass too.

## Bugs found

Both bugs are in `crates/hst-sim/src/effect.rs`. They affect every disc, not only EU.

1. Wet puffs moved in the wrong direction in y.
   - Before: they moved -0.01 a frame.
   - After: they move +0.01 a frame, as the game does. Game y points down, so the puffs sink toward and into the court. The renderer flips y, so it now draws what the original draws.
   - Before the fix, `wet_court_fifty` fails at frame 832 with "puff 0 pos". Both smash cases fail at frame 16.

2. An effect ended when its morph track ended. The game keeps it until its alpha (fade) track ends too. The spray's fade runs longer than its morph, so the port cut the spray off early.
   - Before (with fix 1 applied only): the test fails at frame 841 with "spray live".
   - After: it passes.

## Reproduced

Yes. Both bugs fail on main's `effect.rs` and pass after the fix.

## Not verified / not 1:1

- The smash marker's hold at the end of its morph (87.5 on EU) was never reached. The longest recording reaches 78.
- Smash debris (the clods, B680's bounce_debris) was not recorded on EU. `record_bounce` does not capture the clod object. The clods count whole frames like the puffs, but they are unchecked at 50 Hz.
- Every recording is poked, not a natural match. Lobs are forced, the receiver list is written, the weather schedule is written, and for the dry smash the court dries mid-point. Court 6 only, with one wet and one dry smash landing.
- With the dry poke but +0xd12 left at 0 (court neither wet nor dusty, which cannot happen in a real match), the game keeps a frozen puff that the port drops. Not ported, since it cannot happen in play.
- The renderer's drawing of the sinking wet puffs was not compared by eye against PCSX2.
- Both fixes change the US build too but were recorded only on the European disc: there is no US wet-court recording. The effect-end rule (wait for the fade) applies to every effect; only the spray has a fade longer than its morph in the recordings. All 361 hst-sim tests (the US effect tests among them) still pass.
- The test tells the port a bounce is a smash from the game's crater flag, so a wrong crater start frame is not caught: only the crater's clocks, weights and matrix from its start are checked.
- `smash_eu.bin` (a recording that starts mid-crater) is in fixtures/b1126 but no test reads it.

## Files

- `crates/hst-sim/src/effect.rs`: the two fixes (puff direction, end of effect waits for the fade).
- `crates/hst-sim/tests/effect_fifty.rs`: the five 50 Hz tests above.
- `tools/record_bounce.py`: `BOUNCE_LOBS`, `BOUNCE_RAIN`, `BOUNCE_DRY`, and the spray model.
- `tools/record_marker.py`: `MARKER_HUMANS` and `MARKER_LOBS`.
