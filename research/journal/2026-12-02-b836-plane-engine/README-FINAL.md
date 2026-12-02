# B836 — Aloha Beach plane engine sound (done)

Task: the plane that flies over after a game or set is won makes no engine sound (user, 2026-12-02). Find why it is
silent: play never starts, volume or pan wrong, sound id or bank wrong, or the plane does not trigger.

Done. The human decided (2026-12-02) that the engine plays under the Sound Effects slider.

## When the plane flies (original vs ours)

- Original, watched over PINE without forcing anything (`scripts/b836_plane.py setup`, then `watch`; P1 serves
  then stands, bot opponent; logs in `context/b836/run1`, `run2`, `run3`): the plane flew after a game won on a
  return winner (point kind 2), and did not fly after a game won on a plain point (kind 0). Across 3 runs of 6 to
  14 points there was exactly one flight each, always after a game won on a named point.
- So "after every game" is not the original. It is a game or set won on an ace, a return winner or a smash winner,
  plus a fourth named kind that our port still misses (see the B261 note).
- Ours uses the same rule: in our app's log, a game won after a 5-shot rally sent no plane.

## Our sound path works when it flies

- Our app, release build, court 2, all-CPU singles, with a temporary debug switch that made every game win count
  as named (removed afterwards). When the plane flew, the engine play (court bank program 7, key 30) started at
  volume 79 from the plane's bearing, was re-levelled every tick (84, then 127 overhead, then 0 past z −550), and
  stopped at the reset. The play id was non-zero and the voice was playing throughout.
- The court 2 bank holds that sequence: one key-on (note 50, velocity 120) and a sustained loop. Rendered alone
  through our mixer it peaks at about 0.19 at volume 100; its spectrum peaks at 208, 500, 160 and 101 Hz, which is
  an engine drone.
- In the original's sound output (PCSX2 routed to a temporary null sink and recorded, `scripts/tone_track.py`,
  `context/b836/run3`), the 208 Hz and 500 Hz tones rise above their surroundings (ratio 2 to 8 against about 1)
  during the plane's flight. They are mixed with the crowd and umpire. This is consistent with the same sound,
  but it is not a clean isolation.

## Likely reason it is not heard

- Our flyover plays in the Ambience volume group. Court bank program 7 holds creature and emitter sounds (M111),
  and that group defaults to 5/10, i.e. half amplitude.
- The crowd applause that starts with the plane is in Sound Effects at 10/10.
- In the original there is no separate ambience volume: the engine is mixed by the game like its other sound effects. Its level against the applause was not measured (the recording isn't a clean isolation), so the masking explanation is likely, not proven.
- With the user's own settings (master 4, Ambience 5), the engine comes out at about a fifth of full scale, under
  the post-game applause.
- Moving it to the Sound Effects group would contradict M111's definition of that group, so this is asked rather
  than done.

## Tests added

- hst-sim `tests/npc.rs` `beach_plane_flies_over`: the flyover's play starts at a non-zero volume (> 64). The
  formula gives about 77 at its start position (z ≈ 344).
- hst-base `audio.rs` `flyover_engine_is_heard`: court 2's program 7, key 30, started with `play_toward_as` under Sound Effects at
  volume 77 (Ambience slider at 0), is audible (peak > 0.01). It gets louder when re-levelled to 127, goes silent at 0 while still playing, and is
  audible again once turned back up.

`flyover_engine_is_heard` also pins that program 7 is in the Ambience group by default, while the flyover plays it under Sound Effects.
The tests do not run the real `npcs.rs` path; that path was checked with a temporary debug log (removed).

## Scripts

Under `research/journal/2026-12-02-b836-plane-engine/scripts/` (committed with this entry):

- `b836_plane.py`: `setup` / `watch [zero]` against the original over PINE.
- `envelope.py`: RMS per step around a moment in a recording.
- `tone_track.py`: tone presence at the reference peaks.
- `match_spectrum.py`: spectral similarity to the reference. Noisy, inconclusive.

## Not verified / not 1:1

- Our app's real output was not heard. `--shot` runs, the only unattended way to run it, are silent by design, and
  a plain window would pop up on the user's desktop. Our side is verified in-process: the debug log of the
  play and turn calls, plus the mixer test. It is not verified from the speakers.
- The original's engine was not isolated cleanly in its recording; it is mixed with the crowd and umpire. Its
  presence is inferred from the tone tracking.
- The flight in ours lasted until z ≈ −637 before the reset stopped it. B261 measured the original's reset at
  z ≈ −406 (about 3.1 s). Not chased here; the sound stops at the reset either way. Worth a follow-up check.
- The pause screen holds followed sounds at pitch 0, and `turn` did not restore pitch. So a flyover paused
  mid-flight could stay silent after resuming. B846 has since fixed it: the pause closing gives followed sounds
  their pitch back.
- The engine's level against the applause after the move was not heard from the speakers either (same reason as
  the first bullet); it now follows the Sound Effects slider at 10/10 by default, the same as the applause.

## Decision and change

The user answered Yes (2026-12-02): the plane's engine follows the Sound Effects slider instead of Ambience, so it
carries over the post-game applause as in the original, which has no separate ambience volume.

- hst-base `audio.rs`: new `Sound::play_toward_as` (play_toward with an explicit volume group); `play_toward` now
  calls it with the slot's group, unchanged otherwise.
- hst-play `npcs.rs`: the flyover (trigger type 6) starts its engine with `play_toward_as(..., Group::Sfx)`. Every
  other court bank program 7 sound (birds, surf, chimes) stays in Ambience. The engine's re-levelling each tick
  (`turn`) keeps the play's group.
- Test `flyover_engine_is_heard` now pins that the engine's play is in Sound Effects and that it is heard with the
  Ambience slider at 0. Checked that it fails if the engine is left in Ambience (peak 0).
- Also in this session: B848 made the plane fly after a game won on a counter (the fourth point kind), so the old
  "fourth named-point kind is still missing" note no longer holds.
