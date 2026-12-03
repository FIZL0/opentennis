# B862 — white flash at the match end

## What showed it
User's clip (2026-12-02, 60 fps capture of a match end). On the frame the HUD's name tags go (the match's last tick)
the whole court picture lifts: mean luma 107 → 131 in one frame, shadows ~50 → 71, mid-tones ~101 → 135, highlights
barely (196 → 202). It then settles a little brighter than before (~+5 to +9), with the 25 % frame persistence
trailing it out, until the dissolve into the ceremony.

## Cause
The court's look (light, fog, clear colour, clouds, rain: `hst_base::weather::apply`) follows the weather schedule's
current game (`Weather.today()`). On the tick the match ends, the real match goes straight on to the next match's
first serve (B600), which puts the schedule back on its first game (`play::weather::step`, a tick later).

The B600 hold (`match_stats/hold.rs`) swaps the finished match's Game, motions and camera in for the held frames,
but not the Weather resource. So the held picture was redrawn in the next match's first game's weather. That is a
step in brightness whenever that game's weather differs from the last game's (rain/cloudy → clear here), smeared by
the frame persistence into a flash.

HST_STATS-ended matches (how earlier `--shot` checks ended matches) don't go through the hold or the next-serve
reset, so they never showed it.

## Fix
- `match_stats/hold.rs`: the held Picture also carries the Weather resource, swapped in after each fixed tick and out
  before the next, exactly like the Game copy. Every tick still runs on the real weather (state hashes unchanged), and
  the frames keep the finished match's look until the ceremony or result page is up. The weather change then lands at
  the dissolve's cut, under the fading still.
- Test: `the_match_end_holds_its_last_picture` now also gives the match a weather schedule (rain in the first game,
  clear in the second, the match's last). It asserts the frames keep the last game's weather while the real match's
  schedule goes back to game 0, and that the same state hashes come out with and without a window.

## Check
- `tools/shot.sh` with `HST_CLIP` (1/60 s clock, every frame saved), a natural 1-game singles bot match on court 1
  (`HST_WEATHER_SEED=1234 --sets 1 --games 1 --singles --pads -,-,-,- --court 1`), frames from 162.3 s.
- Before (`context/b862/run11`): frame 91 (match end) mean luma 108 → 114 → 117, the court visibly washed out.
- After (`context/b862/run12`): 108 flat through the hold (largest frame-to-frame mean change 0.03, 99th-percentile
  pixel change 2/255), then smooth through the dissolve; no all-white or bright frame.
- HST_STATS-ended matches checked: no flash either way.

## Not verified / not 1:1
- The user's single extra-bright frame (131 against the ~116 it settled to) wasn't reproduced exactly: the shot runs
  step a fixed 1/60 s clock, the user's ran in real time. The cause (the weather switch under the held picture) and
  the fix cover it, but it wasn't watched in a real-time run on the user's machine. Real-time per-frame screenshots
  aren't usable here: they collide with the dissolve's own screenshot and skip the dissolve.
- Which weather the original shows over its ceremony after a weather change isn't checked against the original. The
  port now changes to the next match's first game's weather at the dissolve's cut (presentation only, in-match
  presentation rule).
- Frame persistence and the dissolve unchanged; no PCSX2 comparison (presentation only, "feel right" rule).
