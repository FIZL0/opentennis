# B890: bug recordings replay one match from its setup

## What it does

Bug recordings now carry each match's setup. `HST_REPLAY=FILE --match N` (N counts from 1) starts that match directly, skips the menus, and plays only its frames.

## What is recorded

Both fields are optional in the .hstrec frames. Old recordings still read.

- `m` (the frame after the menus start a match, from `match_mode` in crates/hst/src/main.rs via `bug_record::match_started(flags)`): the match's flags as on the command line. That covers characters, outfits, court and stage, rules sets, games and singles, sides and pads (`--pads`), names, CPU rows (through outfits), umpire, and mods by folder. It also records each mod's id, version and folder name, the front end's dice count, and the session clock at that moment.
- `ms` (the frame after the match setup takes its seed, from `match_weather` via `bug_record::note_seed`): the shared generator seed and the rand() state that all of the match's generators come from.

## How one match replays

The cut is made in crates/hst-base/src/bug_record/match_start.rs (`cut`), and playback is in replay.rs (`one`). The span runs from the match's start to the next loading screen after the match's own. That loading screen leads back to the menus or into the next match. It also ends at the next match start.

The first frame gets the pads that were connected, with any button or stick that was held still held. Held keys and the window size are set as they stood. The app then starts that match instead of the menus (main.rs, `bug_record::replay_match`). It uses the recorded seed (`bug_record::replay_seed`), and the dice count and clock are restored.

## Mods

Each mod named by the flags is looked up by id and version among this machine's mods, whatever the folder is called. If it is not found, the mod store's listing is searched for that id at that version. The mod is installed into the replay's scratch folder (`replay-mods/`), never into the developer's own mods folder. If the store has no match either, the replay prints `HST_REPLAY: mod <id> (<folder>) version <v>: ...` and exits.

`--court-mod-id` and `--umpire-mod-id` now become folder flags.

## Test

In crates/hst-base/src/bug_record/tests.rs:

- `match_setup_names_its_mods`: the mod ids and versions are recorded. The mod resolves on a machine with renamed folders and an older copy. The store fallback works. The error names the missing mod.
- `one_match_replays_with_other_mods`: a stand-in game has menu navigation by pad, a loading screen, and a match whose points depend on the seed and the pad. The match is replayed alone, with other mod folders and a shorter loading screen. It gives the same score on the same tick.

The B888 test now shares a lock with this one, because both set the loading-screen globals.

`tools/check.sh -p hst-base bug_record`: 11 passed.

## Real-game check

A Gauntlet singles match was played from the menus with HST_MENU=gauntlet-ladder and scripted keys. It was on Alpine, court 5, Carol vs CPU, `--pads k,-`. Topspin was rebound to Q in controls.txt, because HST_KEYS cannot press J. The recording ran 140 s: 13 points and a fault.

`HST_REPLAY=<rec> hst <iso> --match 1` gave the same 14 `point:` log lines, frame counts included. The replay played 32,595 of the recording's 33,365 frames. The rest were the menus.

## Not verified / not 1:1

- The store fetch at a recorded version was not run against the real store. The unit test uses a stand-in.
- The store listing offers only each mod's current upload per author (main and open PRs). An older version that has been replaced cannot be fetched, so the replay stops naming it.
- The real-game check used no mods and the keyboard, not a pad. B891 covers a pad.
- settings.txt and the data folder's files come from the session's start, not from the match's start. A setting changed in the menus before the match, and not carried by the flags, will not come back in the replay.
- Online matches are not replayable, because their peers are live.
- `--play` matches started from the command line, not through the menus, record no match setup.
