# B1028: an instant replay no longer changes the match

## Bug

Two bug reports from a phone match show a replay changing the score:

- `context/bug-reports/20261209-042616` (lines 1700–1790)
- `context/bug-reports/20261209-043032` (its end, 04:30:08–12)

The match was court 4 with a court mod's walkers and a mod umpire, singles, iOS touch controls.

When a replay started, it restored the serve snapshot and re-ran the recorded pads. The match then simply carried on from the replay's end state. So any re-run that went differently from the live point replaced the live result, score included.

## Reproduction

- The recording can't be replayed: bug recordings don't store touch input, and `HST_REPLAY` of it logs no points.
- Instead, the test `a_replay_that_goes_its_own_way_leaves_the_match_as_it_was` (`crates/hst-play/src/play/instant_replay/resume_tests.rs`) forces a re-run to go another way by flipping the ball's x/z velocity once per replayed rally.
- On the old code (without the resume step) it fails: `replay 1 (nudged true): the match went on elsewhere, score ([0, 1], [0, 0]), live ([0, 1], [0, 0])`.
- With the fix it passes: `7 replays, 7 went another way`.
- So `--reproduced yes` refers to this mechanism. The device's own divergence was not reproduced.

## Fix

- New `instant_replay/resume.rs`.
- `keep` saves a full snapshot of the live match when the playing replay starts.
- `put_back` restores that snapshot when the replay's pads run out.
- `put_back` keeps from the replay's end only what a replay changes on purpose:
  - instant-replay counts and flags
  - rand() run on (B989, so the next points' seeds still match the original)
  - lens flare
  - camera and previous view
  - carts
  - the replay recorder, replay camera, pacing, cut-away director and footstep debris
  - the sounds' heard tick
- If the replayed point's state hash differs from the live one, it logs a warning.

## Tests

`check.sh -p hst-play instant_replay`: 20 passed.

- `a_replay_reruns_its_point_and_leaves_the_match_as_it_was`: a headless singles match with a scripted human pressing □ after every point. Each replay tick's state hash must equal the live hash at the same tick (8 replays, 3582 ticks compared). Each replayed point must end with the same score. After the replay, the match must equal the match at replay start.
- `a_replay_that_goes_its_own_way_leaves_the_match_as_it_was`: see Reproduction.
- An exploratory sweep (courts 0, 4, 5, 6 × seeds 1–5) found the headless re-runs exact everywhere. It was removed before landing.

## Not verified / not 1:1

- Why the phone's replay diverged is unknown. Headless re-runs are exact, so the cause is in a system only the real app runs. Likeliest lead (from reading the code): human stick steering flips by the camera eye, which the replay camera rewrites during a replay. Other suspects: the replay camera writing the camera state that NPCs or carts read, own/split camera writers, touch input. Follow-up: B1028a.
- Not checked on a device or in the windowed app. The fix is proven only headless.
- Presentation is not 1:1 (by design per PLAN): the replay can still look different from the live point when it diverges. It just can't change the match any more.
