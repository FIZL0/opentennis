# B891: Rematch replay gives the same points

Check that a Save Bug Report replay of a pad-played match gives the same points as the recording (B888's fixes).
Result: yes, after one more fix. Matches started from the menus always replayed the same. Matches after Rematch
sometimes didn't. The cause was the court intro's clock under a loading screen.

## Method

- Desktop build with B888, pad driven through a virtual pad (`tools/vpad.py`). Singles from the menus, then Rematch
  from the result screen.
- Recorded 4 sessions: run 1 had three matches (the last two by Rematch), run 2 had two (the second by Rematch),
  run 4 had a menus match then a Rematch.
- Replayed each recording with `HST_REPLAY` and compared every `point:` line and the bounce lines. With a temporary
  per-tick log (since removed), also compared every match tick's phase, pad, player positions and shared random
  generator state, and `fastest_kmh` in the replay's `saves/career.json`.

## Finding

- A match started from the menus always replayed the same.
- Matches after Rematch sometimes didn't. Replays of one recording didn't even agree with each other: 1 of 4
  replays of run 2 matched.

## First differing tick

- Pad input matched tick for tick at first. Then presses landed one tick off from about match 2's tick 178 (a stick
  release recorded at tick 178 replayed at 179).
- Later the shared random generator was reseeded differently at the next point (different `rand` draws). Points
  diverged from there.

## Cause

- The court intro holds the match until it ends. Its clock adds up each frame's real time, starting from the frame
  the game takes its loading screen down.
- The game takes the cover down at the start of a frame (the mode's `loaded`, in First). The recorder still counts
  that frame as covered.
- How long the cover lasts depends on the machine's loading (shader compiling). So the replay's loading screen was
  sometimes a frame longer or shorter than the recording's.
- Covered frames pair by position under one loading screen. A Rematch's menu switch and match switch share one. So
  the replay's last covered frame got either the default 1/60 s wait (cover longer) or another covered frame's length
  (cover shorter).
- Measured: the intro's clock got 16.67 ms instead of the recorded 4.14 ms on that frame. The intro then ended 4
  frames early, shifting every later press.

## Fix

- `crates/hst-base/src/bug_record/replay.rs`: under a loading screen, every replayed frame takes the length of the
  recording's last frame under that same loading screen (`cover_end`). Nothing else runs on time under the cover, so
  only the cover's last frame matters. The replay can't know in advance which frame that will be.
- Test `intro_clock_starts_the_same_after_a_loading_screen_of_another_length`
  (`crates/hst-base/src/bug_record/tests.rs`): a stand-in game lifts its cover a frame before the recorder sees it,
  and has an intro clock. Replays with a longer (8) and a shorter (3) cover than the recording's (5) must give the
  same clock. It failed before the fix (16.67 ms vs 7 ms) and passes after.
- All 12 `bug_record` tests pass.

## Results after the fix

- Run 2 replayed 3 of 3 times identical to the recording, every tick of both matches.
- Run 1 replayed with all 26 points and all bounces identical. Before the fix its last match's points differed.
- Fastest serve equal in recording and replay: run 2 107.60 km/h, run 1 150.03 km/h, run 4 139.57 km/h.

## Left over

- The winners' ceremony starts when its disc read (a background job) finishes. So how many match ticks run after
  match point varies: one of six replays ran 2 fewer. Points and stats aren't affected. Filed as B897 (after B891,
  `crates/hst-play/src/play/match_stats/ceremony.rs`).
- When the recording's loading screen began a frame sooner than the replay's, the replay plays one uncovered frame
  of its own (1/60 s) on the old screen. Seen at a match start, with no effect found.

## Not verified / not 1:1

- Not checked against the original game. This is a replay check of our own build, so no PINE comparison was needed.
- Only singles against the computer with one pad. Not doubles, several pads, online or the mobile builds.
- The recordings were made and replayed on the same machine. Not replayed on another machine with different load
  times. The fix targets exactly that case, but it wasn't run across machines.
- The ceremony tail ticks above (B897).

Review note: every frame under a loading screen now takes the length of the cover's last frame, so a long hitch on
that frame makes every covered replay frame that long. Under the cover the match clock is paused and `loaded` counts
frames, not time, so only presentation (fades) could run faster there; not seen in these replays.
