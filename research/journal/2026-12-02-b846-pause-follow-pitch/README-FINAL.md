# B846: Pause keeps the match sounds that follow the play speed

## What changed
- The pause screen held every sound that the match re-levels each frame (the flight whistle, the Aloha Beach plane's engine) at pitch 0 (`Sound::hold_followed`, from B77).
- Only `Sound::update` re-pitches a sound. `Sound::turn` (used by the flyover and the whistle's rush) only re-pans it. So after a pause the plane's engine stayed at pitch 0, which is silent, for the rest of its play.
- Queued key-ons of a stilled play also kept play speed 0.
- Fix in `crates/hst-base/src/audio.rs`: `hold_followed` now records each stilled play's voice pitches and queued play speed in the mixer's match tags, so `end_match` drops them. `hold(false)` (pause closes) gives them back. An `update` before then drops the record, so a fresh pitch wins. Stilling twice in one pause (the two pause paths both call it) keeps the first record.
- Tests:
  - `engine_goes_on_after_a_pause` (disc fixture): the engine sounds, is held silent at pitch 0 during the pause, gets its pitch back on resume, and is heard after the next re-pan. Confirmed it fails without the fix.
  - `unstill_gives_back_the_first_pitch` (no disc).
- `tools/check.sh -p hst-base audio`: 153 passed.

## Not verified / not 1:1
- Not listened to live, in PCSX2 or in our build. The task was to read the fix in the code, not try it. The run is unattended, and the fix is an internal mixer state restore, proved by the unit test.
- Not compared to the original: whether the original's engine resumes at exactly the same sample point after a pause was not captured. Ours resumes where it stopped, as B77's whistle does.
