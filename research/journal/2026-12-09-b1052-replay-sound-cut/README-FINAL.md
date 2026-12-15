# B1052 — instant replay: match sounds keep playing into the replay

## Task

At the start of an instant replay, every match sound should be cut, as the original does. B1034 only cut the
reaction voice lines, and only at the replay's start. Presentation only: no sim RNG draw changes and no match
timing change.

## What the original does

Measured on PCSX2 save slot 4, doubles. The probe logs are in `context/b1034/` (scratch, not in git): `sq4`,
`sq4b`, `sq4_9`, `sq4_25` (replay asked with square) and `own4`, `own4b` (the game's own replay forced).

- A few frames after the replay's set-up, the original sends an envelope change to every voice still sounding:
  a fast linear release (release rate 8, about 11 ms from full).
- Then it sends one key-off for all of them.
- Square: 5 frames after the set-up, in all four slot-4 runs.
- The game's own replay: 15 frames after the set-up, in both runs.
- One other run, slot 3 (`sq3_15`), showed the cut 2 frames after the set-up, with one voice sounding. Not
  explained yet.

## Reproduction

New test `crates/hst-play/src/play/instant_replay/cut_tests.rs`, `a_replay_start_cuts_every_match_sound`. Bot
singles, line-up [6,1]. A stand-in match sound is started in the post-point, and the replay is forced once as
square and once as the game's own.

On main's code it failed:
`Toss: the match's sounds cut at replay tick None, the original's at 5: [true, true, ... ]`. The match sounds
were never cut.

## Fix

- `Sound::cut_match` in `crates/hst-base/src/audio.rs`: every match-tagged voice gets the fast release and is
  keyed off. Match plays that are still to key on are dropped. Non-match sounds play on, and so does the BGM.
  Streamed loops (`play_loop`, which court mods use for ambience) also play on.
- New `crates/hst-play/src/play/instant_replay/cut.rs` schedules the cut at the replay's set-up: 5 ticks after it
  for a square or triangle replay, 15 for the game's own replay. The count runs on the replay's own tick count,
  so it rolls back with the match and a rollback re-run does not fire it early. A live set-up before the cut is
  due drops it.
- `reaction_voices::cut` now calls `cut_match` and clears its list of reaction lines. The replay start no longer
  calls it directly.

## Tests

- `cut_tests` (`a_replay_start_cuts_every_match_sound`): passes, with the cut at tick 5 (square) and tick 15 (own).
- hst-base `a_replay_cut_silences_the_match_sounds`: passes.
- `reaction_voices` `a_replay_cut_stops_the_match_sounds`: passes.
- `tools/check.sh -p hst-play instant_replay`: 25 passed. `reaction_voices`: 3 passed.

## Not verified / not 1:1

- Triangle (start over / ask again) uses square's 5 ticks. Not measured on PCSX2.
- Slot 3's single 2-frame run is not explained. It had one voice only, so the set-up timing may differ there.
- Streamed loops (court mod ambience, weather) and the BGM are not cut. The original's probe ring only shows SPU
  voices and no stream commands, so this is unknown rather than shown to be different. A loop starts once per match,
  so cutting it would leave a court mod's ambience silent for the rest of the match.
- The release is modelled on the SPU2 fast release. Not compared by ear on the desktop build.
- Order within the cut tick is not checked. In ours, a sound started on that same tick is cut too.
