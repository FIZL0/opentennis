# B1119 — Japanese crowd: the off-stand cheer tones

## Reproduced

On main, gallery_matches_the_game on the Japanese disc (HST_FULL_TESTS=1) counted 5 program 10 key 3 cheer tones at a level no stand gives, and left them out. They are frames 1285, 1303, 4947, 5438 and 6617 of fixtures/m163a1a/jp-hits.bin.

## What they are

- None is an extra crowd sound. All five are the ordinary rolling cheer (program 10 key 3). There is nothing for sound.rs to port; the test misread them.
- 4947, 5438 and 6617 (and 4929, 5420 and 6599 before them): a cheer's sequence has two key-ons, the second 18 ticks after the first, at the second note's level. When the next cheer came 17 or 18 ticks after the last one, its first key-on fell in the same frame as the last cheer's second key-on. The test dropped every key-on 17 to 18 ticks after a heard cheer, so both were lost. The new cheer's second key-on, 18 ticks later, then looked like a first key-on at an odd level. Fitting levels over every program, key, bearing and volume in the bank gave the cheer's second note at a stand at volume 115 each time.
- 1285 and 1303: the cheer at stand 270 keyed on at pitch 1.0 with the sequence's own unplaced, centred level (sequence volume 127 on both sides, L = R = 6278). Its pitch (0x10a8) arrived the frame after, and its second key-on (1303) had the stand's level. A second cheer (1237) had the same late pitch with a placed level. This is like the bounce key-on with the unplaced level in B1109.
- "After the crowd is hushed": 6617 is the second key-on of a cheer begun at 6599, before the serve set-up at 6605. A started sequence plays out.

## What changed

Only crates/hst-sim/tests/sound.rs, in gallery_matches_the_game.

- A heard cheer's second key-on is now matched one for one: same program and key, 17 to 18 ticks on (18 on the US), same pitch, and at the second note's level at the first's stand and volume. This is checked on all three discs. Any other key-on in that frame is a new cheer.
- Japanese only: a first key-on at pitch 1.0 takes its pitch from the voice's pitch set in the next frame. One at the unplaced level is placed at the frame's play.
- Japanese checks added: the cheers go round the stands (by level, since a level can't tell front from back stands), 12 to 40 vsyncs apart (the first after an applause up to 2 early, a late-pitch key-on 1 off), and every cheer's second key-on is heard. The "odd" allowance of up to 5 is gone.
- All 17 sound tests pass on US, Europe and Japan.

## Not verified / not 1:1

- Why the Japanese library sometimes sends a cheer's key-on before its pitch (and once before its level) is not known. The test accepts this on the Japanese disc only. No US recording shows it.
- The stand order is checked by level, so a front stand and its back mirror aren't told apart.
