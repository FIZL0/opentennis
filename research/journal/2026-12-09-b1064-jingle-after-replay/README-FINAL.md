# B1064: the won jingle plays after the own instant replay

## Problem

The game/set-won jingle, and the match-end win/lose jingle, was cued at the point's verdict. When the game's own instant replay was coming, the jingle was heard in the live post-point, before the replay, and a second time under the replay, because the replay re-runs the verdict.

## Reproduced

On main's code, the new test `the_won_jingle_waits_for_the_own_replay` (crates/hst-play/src/play/instant_replay/jingle_tests.rs) failed:

- Plain bot match: match-end jingles were cued early, at `(3, coming)` and `(3, under replay)`, twice.
- Forcing the own replay at every allowed point: the game jingles and the match jingle were cued while the replay was coming, and again under the replay.

## Fix

In crates/hst-play/src/play/instant_replay.rs:

- A new system `hold_jingle` runs after the sim and before the sound/BGM director (`play_sounds`). It moves a won jingle cued while the game's own replay is coming into `Instant::held_jingle`.
- During the replay, the re-run verdict's jingle is dropped while one is held.
- When the replay's pads run out (`end_queue`), `release_jingle` cues the held jingle, so it and its BGM fade start the tick after the replay ends.
- If the replay won't come after all (its settings changed before it started), the held jingle is cued while the post-point lasts; one still held at the next serve set-up is dropped, since cued then its BGM hold would last through the next point (found by the spec review).
- The change-ends tune is untouched. Points with no replay keep the verdict timing.
- The sim never reads the cue, so there is no RNG or match timing change.

## Test

- Plain match: 2 game jingles at the verdict, 2 match jingles right after their replay, none early.
- Forced replay: 3 jingles right after replays, none early.
- All 31 instant_replay tests pass.

## Not verified / not 1:1

1. Not compared with the original in PCSX2. The brief states the wanted behaviour; this is presentation only.
2. After a game that changes ends, the change-ends tune now starts about 242 ticks (4.0 s) after the released game jingle (it was about 280 ticks after the verdict). The jingle's length was not measured. If it runs past 4 s, the change-ends tune would cut it.
3. A □ replay (requested after the live jingle had already played) still hears the jingle again in the replay, as before (B994's design). Only the game's own replay, or a □ replay that took the jingle over, holds it.
