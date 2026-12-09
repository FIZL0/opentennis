# B1054: court mod BGM as Ogg Vorbis

## Problem

A court mod's `sound/bgm.ogg` was picked as the court's music (`mods_court.rs` looks for `sound/bgm.wav`, then `sound/bgm.ogg`), but it never played. `Track::read` in `crates/hst-base/src/audio.rs` only parsed RIFF PCM16 WAV, so the Ogg file read as `None` and the layout court's BGM played instead.

## Decision

Decode Ogg instead of dropping the lookup. The mods repo's court standard (`standard/HST-COURT-UMPIRE-STANDARD.md`) says `sound/bgm.wav (or .ogg)`.

- Added the `lewton` crate: a pure Rust Vorbis decoder, already in the cargo cache, with no C dependencies, so it builds for wasm and mobile.
- New `vorbis_frames` in `audio.rs` decodes the whole file to interleaved PCM16.
- `Track::read` tries WAV, then Ogg.
- The decoded length is cut to the last page's granule position. Vorbis pads the last packet: the test tone came out 11264 frames instead of 11025. Without the cut, a loop over the whole file would have a gap of silence at the seam.
- A damaged tail keeps whatever decoded before it.
- Ambience layers stay WAV-only, since the standard names them `sound/ambience_<n>.wav`.
- The module doc in `mods_court.rs` now says `sound/bgm.{wav,ogg}`.

## Reproduction and test

- Test: `audio::tests::a_court_mod_ogg_reads_as_a_stream`. It uses a synthetic 0.5 s stereo 440 Hz tone at 22.05 kHz, made with ffmpeg/libvorbis, stored as `crates/hst-base/tests/data/tone.ogg` (4.6 KB, our own data).
- Before the fix: failed with "an Ogg Vorbis BGM reads" (`Track::read` returned `None`). Log: `context/b1054/before.log`.
- After the fix: passes with 2 channels, 22050 Hz, loop `[0, 11025]`, tone audible. Log: `context/b1054/after.log`.

## Not verified / not 1:1

- Not played in a live match with a real Ogg court mod, since none is installed. The match path reads the file through the same `Track::read` that the test covers.
- Court mods are an addition, so there is nothing in the original to match.
