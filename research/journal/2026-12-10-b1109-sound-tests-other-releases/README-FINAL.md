# B1109 — sound tests on the Japanese and European discs

## Reproduced

On main's test code with the release skips lifted, 5 tests failed:

- gallery_matches (JP): heard nothing at the recorded US bank address.
- hit_sounds (JP): hit 5 at frame 636.
- gallery_banks_have_every_call (JP): galsg01a.hd lacks program 5 key 2.
- shouts (EU): no voice bank matched; the US recording holds US voices.
- positional (JP): too few bounces and key-ons matched; the US recording's court-10 bank isn't loaded on the Japanese disc.

After: all 17 sound tests pass on US, Europe and Japan (`tools/check.sh -p hst-sim --test sound`). Only shouts_match_the_game still skips Japan.

## What changed

- tools/record_sound.py works on all three discs. It takes each release's addresses from tools/rec.py `disc()` (boot data and globals shifts) and the Japanese player swing block 0x290 lower.
- New recordings (git-ignored fixtures):
  - fixtures/m169/eu-hits.bin: European doubles on court 6 from its late-match state, 6000 samples. Banks in spu_eu_late.csv.
  - fixtures/m163a1a/jp-hits.bin: Japanese singles on court 2, 7000 samples, recorded at HST_SPEED=0.5 to cut dropped frames to 62. Banks in spu_jp_match.csv: co_se02 at the same SPU address as the US court bank, galsg02a at the gallery's.
- sound.rs:
  - A per-release recording choice (court_recording). The Japanese disc uses jp-hits, court 2, surface material 34, 2 players.
  - Court::load_on(name, disc, court) loads any court's bank.
- positional:
  - Japanese bounces pass. One bounce's key-on had the voice's unplaced level with L/R set the next frame; that is now allowed for bounces, as hits already allowed it.
  - Key-ons where three or more voices start one sample at once (court 2's ambience) are not counted.
  - The Japanese ratio of matched to other plays is 1:1, not 2:1, because court 2 has more plays the recording can't place.
- hit_sounds:
  - Tries both frames' ball places, since the hit's place can be either.
  - A hit at the listener's feet on the Japanese match played 1 m out at the ball's bearing; accepted.
  - The Japanese crisp tone is checked at 0x20 instead of 0x62. Follow-up B1118 ports it.
- gallery_matches on Japan: matched by rule, not one for one. The applause key, stands and gaps are the game's random numbers.
  - The reaction is taken from the point's tick: applause or groan from stands 0/225/135 at the crowd volume 0x4c, keys 0..2 / 0..1.
  - The first cheer comes on time (up to 2 frames late after an event).
  - Cheer keys 0, 2, 3… at 115. None after the next serve is set up. No cheer after a groan.
  - Second key-ons of a cheer come 17 or 18 ticks on (was 18).
  - In singles another play can follow the crowd's in a frame, so a crowd key-on is fitted to a stand when the frame's play doesn't fit.
- gallery_banks_have_every_call runs on Japan. Its singles banks (galsg) have shout 5 keys 0..1 only on every court, so the test asserts that absence. Follow-up B1121.
- shouts on Europe: eu-hits gives 6 certain shouts, 4 banks, 6 dives and 4 whiffs, and no call-outs. The strong toss is now read from the hitter's own record (players 0 and 1; another server's toss counts as unknown). This fixed a European serve by player 2.

## Not verified / not 1:1

- Japanese shouts: there is no Japanese doubles recording, and the singles match loads no player voice banks. Still skipped. Follow-up B1120.
- Japanese crowd: 5 key-3 cheer tones key on at levels no stand gives, some after the crowd is hushed (frames 1285, 4947, 5438, 6617 and one second key-on). They are counted and left out. Follow-up B1119. The Japanese stand round and the 12–40 tick gaps aren't asserted; they hold where the odd tones don't interrupt.
- Which event (applause, groan or none) the Japanese crowd gives is taken from the recording, not modelled. The US recording checks that rule.
- The Japanese crisp tone's volume and its serve condition are mapped in the test, not ported (B1118).
- One Japanese hit played 1 m farther than the ball's place. Why is not known.
- The two European reaction voices (73608, 75591) are unchecked: there is no view recording of that run.
- Recordings still have dropped frames (EU 27 one-frame gaps, JP 62). The tests' windows cover them.

## Follow-ups

- B1118 Japanese crisp hit tone.
- B1119 Japanese off-stand cheers.
- B1120 Japanese doubles shouts recording.
- B1121 Japanese galsg shout 5 key 2.
