# B983a: instant replay marker pulse (reproduction)

During an instant replay, the original's gold "Replay" marker pulses. Ours is steady. This entry
records the reproduction and the first measurement. The port is not done; it moved to B983a1.

## Bug / reproduction

- Before: our gold "Replay" marker is drawn at full strength through a replay's serve and rally.
  The original pulses: full, faint, gone, full.
- Reproduced: yes.
- Captures from main's code show the marker at full strength in every shot:
  `context/b983/after43` and `context/b992/cam43/t020.4.png`.

## Measurement so far

- PCSX2 copy 2 at 0.02× speed, scratch save slot 8 (a □-asked replay, doubles).
- A burst of `tools/screenshot.sh` shots, with the vsync count logged per shot:
  `context/b983a/pulse1/log.txt`, taken with `context/b983a/orig.py burst`.
- `context/b983a/mark.py` scores the share of the marker's yellow pixels in each shot.
- The first 20 samples are about 7–8 vsyncs apart. The marker is on for two samples, then off for two,
  repeating. The on-runs start near vsync 7366, 7397, 7428 and 7456, so the period is about 30 vsyncs.
  29–31 is not pinned down.
- Some samples catch the marker partly faded.
- From the rally's slow-motion part on, the score was 0. Not checked: whether the marker hides there,
  or whether the yellow-pixel metric fails.

## Not done here (B983a1)

- Fitting the period and the fade curve from a denser burst.
- The port: alpha over frames in `crates/hst-play/src/play/instant_replay/hints.rs`, with its unit test.
- The after captures, side by side with the original.

Why: this session ran out of context after doing B992 first.

## Not verified / not 1:1

- Period and fade shape are estimates from 20 samples.
- Marker behaviour during slow motion is unknown.
