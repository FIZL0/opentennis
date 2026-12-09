# B850b: per-match debug report and per-launch log

Task: a report for each match, and a log per launch, so a shot run can't overwrite a player's `hst-log.txt`.

## What landed

- **Match report** (`crates/hst-play/src/debug_report.rs`, tests in `debug_report_tests.rs`). One file per match in `<data dir>/match-debug/`, named by UTC start time (`YYYY-MM-DD_HH-MM-SS.txt`, with `-2`, `-3` if two start in the same second). The newest 50 are kept. It is written as the match goes:
  - A header when the match's Game resource appears: version and build, start time, mode, singles or doubles, sets and games, rules release, per-player character, costume, person or computer, hand swap, handicap and mod, court, stage, umpire, the Challenge rules when set, the full Setup, graphics settings, GPU, window and present mode, OS, installed mods with versions.
  - `== Ended ==` from the mode teardown: "finished" if the score says the match is over, otherwise "quit before the end". An app exit seen after the exit systems gives "the game was closed during the match". Each has the UTC time, time since the report opened, and the score.
  - `== Back at the menu ==` 60 frames after the next mode starts, with the menu hand's state. If the hand is not on screen (the home page has none), `== Menu hand on screen ==` is added when it first shows, polled every 30 frames for up to 5 minutes.
  - `== Next ==` if another match starts with no menu in between.
  - No report for `--shot` runs, HST_REPLAY bug replays, or runs with no primary window (tests).
- **Menu hand probe** (`crates/hst/src/play/main_menu/cursor.rs`, `report`, registered through `debug_report::menu_hand` from the hand's setup). It reports image size, quads on screen, page, look-due flag, wag frame and clip length, turn, materials, textures, camera state, meshes and joint counts. A mesh kept only on the GPU is counted on its own ("on the GPU only"): reading its vertices panicked Bevy in the first live run.
- **Hooks** in `crates/hst-play/src/mode.rs`: `running()`, `debug_report::left` at the top of teardown, and `watch` in Last after ExitSystems.
- **Per-launch log** (`crates/hst-base/src/logfile.rs`, `launch_log`). Each launch writes `<data dir>/logs/<UTC>-<pid>.txt`, the newest 20 of each kind (players' launches, `--shot` runs) kept, so shot runs never push a player's logs out. A player's launch hard-links it as `hst-log.txt`; the previous file is still renamed to `hst-log-previous.txt`. A `--shot` launch writes `…-shot.txt` and leaves `hst-log.txt` alone. Where hard links are not possible, only `hst-log.txt` is written, as before. Both the unwatched-launch path and the Steam/pipe path in `crates/hst/src/main.rs` use it.
- **UTC time text** (`crates/hst-base/src/utc_stamp.rs`), without a date crate.

## Checked

- Live, debug build, scratch `XDG_DATA_HOME`, all-CPU `--play` match, quit from the pause menu (Quit without Saving) at about 30 s, then to the mode page. The report had the header, players, graphics, GPU (RADV), mods, "quit before the end" with score 1-1, a menu section at 1.2 s (title page, hand off screen), and a hand-on-screen section at 10.9 s (Mode page, camera drawing, 1 quad).
- Logs: a normal launch's `hst-log.txt` is the same inode as its `logs/` file. A following `--shot` launch made a `…-shot.txt` and left `hst-log.txt` unchanged.
- Unit tests: report pruning, a bare header naming what it lacks, a headless run writing nothing, clock text, UTC stamps, log pruning.

## Not verified / not 1:1

- A match played to the end ("finished") was not run live, only quit. The finished path reads the same score flag the match's own end uses.
- Windows, macOS and phones were not run. The report uses the same data folder as settings. The per-launch log is desktop Linux and macOS only, as `hst-log.txt` was.
- The "closed during the match" path was not run live. Under a signal kill in tests nothing more is written.
- Character names are indices, because the match keeps no names. Characters with no picks show "default (none picked)".
- Which menu mode started the match (Match, Tournament, Challenge, Gauntlet, Daily) isn't in the report: only the menus know it. Filed as a follow-up. The report has local/online, singles/doubles, sets/games and any Challenge rules.

This is front-end and debug tooling, not about the original game; there is nothing to compare against it.
