# B983a1: instant replay marker pulse (port)

During an instant replay, the original's gold "Replay" marker pulses. B983a recorded the bug and a first
rough measurement. This entry finishes it: the original's pulse is measured, ported, and checked against our
own run side by side.

## Bug / reproduction

- Before: on main, our gold "Replay" marker is drawn at full strength through a replay's serve and rally.
  The original pulses.
- Captures from main's code: `context/b983/after43` (every shot at full strength, from B983a's before set).
- Reproduced: yes.

## Measurement (original)

- PCSX2 copy 2 at 0.02× speed, scratch save slot 8 (a square-asked replay).
- New burst tool `context/b983a1/burst.py`. It presses the copy's screenshot hotkey (L3+R3 on the virtual pad;
  F8 is not bound in the copy). It logs the vsync count and the game's phase tick just before each press, so each
  shot is pinned to within one tick.
- Three passes, about 3 vsyncs a shot, 328 usable shots: `context/b983a1/run1` to `run3`, scored into
  `context/b983a1/alpha.txt`.
- New metric `context/b983a1/alpha.py`: opacity is the marker's yellow fill against its dark rim, relative to a
  full-strength reference. The background cancels, so partial fades read linearly. B983a's yellow-pixel count
  reads 0 below about 60 % opacity, so it could not show the fades.
- The opacity changes once per game tick, not once per vsync. Through slow motion it holds for each tick's
  about 4 vsyncs. This is why B983a's metric read 0 in slow motion: the marker was faint there, not hidden
  (seen on screen too).
- Period: fade-out starts fitted at serve-phase ticks 47.2, 78.2 and 109.2 (where ticks run 1:1 with vsyncs).
  That is 31 ticks. The same phase continues into the rally and its slow motion.
- Shape per 31-tick cycle:
  - fades out linearly from full to nothing over 15 ticks (steps of 1/15; in slow motion it reads 0.20, 0.13,
    0.07, 0);
  - stays at nothing for 2 ticks;
  - fades in over 5 ticks (0.2 a tick);
  - full for 11 ticks, including the fade's start.
- Phase: fade-outs start at tick 16 + 31k, counted from the serve set-up. So at the replay's start, the marker
  fades in over its first ticks.

## Port

- `crates/hst-play/src/play/instant_replay/hints.rs`: a pure function gives the opacity from the match tick count
  since the serve set-up. A small system sets the marker picture's opacity each frame.
- It steps per tick, so in our slow motion (in-between frames) it holds like the original's.
- Unit test `marker_pulses_as_the_original`: start gone, fade-in, full until tick 16, 1/15 steps, 31-tick period,
  and the slow-motion reads.
- `tools/check.sh -p hst-play instant_replay::hints` → 4 tests passed.

## After / side by side

- `--shot` run (`--play --sets 1 --games 2 --court 1 --pads -,k,-,-`, Space every 0.8 s, a shot every 0.1 s):
  `context/b983a1/ours2`, scored with `context/b983a1/alpha_ours.py`.
- Each shot costs our run about one tick, so samples come about one per tick. The marker fades in steps of 1/15,
  is gone for about 2 shots, fades in 0.4, 0.6, 0.8, 1, holds, and repeats. It steps per tick in slow motion too,
  and hides at the point's end as before.
- Side by side: `context/b983a1/side.png`. The original at 1.00, 0.68, 0.42, 0.15, 0.02 is over ours at 1.00,
  0.60, 0.27, 0.07, 0.00. Same look by eye.

## Not verified / not 1:1

- Phase offset of ±1 tick: the original's serve-phase tick counter and our tick count since the serve set-up may
  differ by a tick. A shot can also land up to a tick after its logged tick.
- The 5-tick fade-in and the 2-tick gone stretch come from about 1-tick-resolution samples. Slow motion gave the
  cleanest reads. A 4- or 6-tick fade-in cannot be fully ruled out.
- Whether the pulse restarts when triangle starts the replay over (B992): not measured. Ours restarts with the
  replay's tick count.
- Opacity values are not exact GS alpha steps. Rendering only has to look right (PLAN.md).
