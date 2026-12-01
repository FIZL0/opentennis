# K5 Online Gauntlet and online Challenge

Concept task. No product code changed. Needs the human: the person picks an option, then the build task is unblocked.

Asked 2026-12-01: "we should be able to play gauntlet online" and "challenge online too".
Options page: https://claude.ai/artifact/TaMw1hFxiWnwxtkEiW6hJM (run copy: context/notes/concepts/K5.html).

## What exists (research)

- Gauntlet (`crates/hst/src/play/main_menu/gauntlet.rs`): singles-only rank ladder built from the disc AI table's singles ranks. A run is fully determined by its seed: the next computer player is drawn from seed and win count, avoiding your own character. Saved in `save_game::gauntlet`. `com_rank(.., doubles)` in `main_menu.rs` already reads doubles ranks, so a doubles ladder is possible.
- Challenge (`crates/hst/src/play/challenge.rs`, `main_menu/challenge_screen.rs`, `challenge_match.rs`): disc match table; most matches singles, some doubles with a computer partner. `Progress::setup` gives per-computer-player setup words (AI row, handicap, formation), help levels after losses, grade limit, fixed camera, markers off. `challenge_rules` turns these into match flags (`--setup-words`, `--handicap`, `--fixed-camera`, `--no-shot-markers`).
- Online lobby: mode pill cycles Singles → Doubles → Tournament (`Menu::mode_cmd` in `main_menu/online/cup.rs`). The online cup (F9, concept K2 A) sends the host's drawn cup text to every machine (`Cmd::Tour`, `Cmd::Cup`) and seats each match with `Cmd::Lineup(doubles, seats)`. Machines with no seat watch. Each machine records results on its own copy; the host's text is the truth. Nobody joins once drawn.
- Online match flags (`crates/hst-play/src/play/netplay.rs`, `flags`) carry chars, outfits, court, umpire, sets, games, pads, markers, swap hands and handicaps, but not `--setup-words`. Challenge's computer-player AI rows would need a new room field to reach an online match.
- Mid-match drop already offers "A bot plays for them / Everyone to the lobby / Leave".

## Options on the page

**A. Team up.** Two people as one doubles team vs computer pairs. Gauntlet becomes a doubles ladder; Challenge plays only its doubles matches, with a friend replacing the computer partner.
- Trade-off: changes Gauntlet to doubles, few Challenge matches, online lag, exactly two people.

**B. Race (recommended).** Host sets the rules. Every player plays their own local matches against the same computer players in the same order (shared seed). The lobby shows a live race board (rung, wins, out/left). Challenge race is on a class every player has reached, full rules, ranked by most wins then best Match Rating. Everyone's own save advances; a leaver's row freezes; if the host leaves, the board ends and each keeps their own run offline.
- Trade-off: no shared court, no watching, results are client-reported; new plumbing to keep the lobby connected through a local match.

**C. Host's run.** The host's saved run or progress is used. Turn order: each match is played by the next person in singles, the rest spectate (reuses the cup's `Lineup` and spectate). Guests partner in Challenge doubles matches. Only the host's save advances.
- Trade-off: cheapest build, lots of watching, online lag.

All options: the Online menu gains Gauntlet and Challenge bars; the lobby pill goes Singles → Doubles → Tournament → Gauntlet → Challenge.

Build task: filed blocked until the person picks an option.

## How the page was made

- Screenshots are real: `HST_MENU=<screen> tools/shot.sh` (online, lobby, tour-standings, gauntlet-ladder, challenge-list) from the release build of main as of 2026-12-01 01:30.
- Option screens are HTML mock-ups in the game's style (M PLUS Rounded 1c font, purple grid, pills).
- `agent-runner publish-page` refused the 890 KB self-contained file in one shot; it was published with the Artifact tool, screenshots as separate files.

## Not verified / not 1:1

- Nothing built, so nothing verified. Gauntlet, online Challenge and the race board are not in the original game (our additions), so there is no 1:1 target.
- Mock-ups are hand-drawn approximations, not renders.
- "Every character has a doubles rank" comes from `com_rank`'s doubles argument, not a count over the disc table. The share of Challenge matches that are doubles was not counted (needs the disc table).
