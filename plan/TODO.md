# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F8** Build the option a person approves on concept K2's page: Tournament mode: named entrants, random draw, offline and online | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/tournament.rs, crates/hst/src/play/online.rs, crates/hst-play/src/play/save_game.rs — approved (https://claude.ai/artifact/T22TipUiwAnh5PnjjpRKMm): A — Option A defaults from the page: singles only at first, no late joins online; draw uses its own seed (never the sim RNG); skipped CPU-vs-CPU matches are fully simulated; bracket saved between matches; setup and bracket screens lay out at any aspect ratio. — UI mockup of option A drawn: https://claude.ai/artifact/4W48mfWshkBdimtTPn34RF (main menu row, Who's playing? entrant cards, bracket + next-match panel, absent/computer-match pop-up, champion, online lobby Tournament switch). Build the screens to match it; the person may still change it, so keep layout code separate from the cup logic. — Person's correction (UI mockup v2, same link https://claude.ai/artifact/4W48mfWshkBdimtTPn34RF): Tournament is NOT a main menu row; it is a third choice inside Local (next to Singles/Doubles) and a mode in the Online lobby's Singles/Doubles switch. Setup is a plain list of player names only: no controller or character setup there. Characters are picked per match in the normal character select for the two players in it. — Person's flow (mockup v3, same link): Local opens the existing mode list (Singles/Doubles) and Tournament is its third row (main_menu Screen::Mode); Online lobby's Singles/Doubles switch gets Tournament too. Names only -> draw -> matches play one after another with set players (no character select between: each name gets a random character at the draw, kept) -> after each match's result screen, a Standings screen (bracket + W/L/games table, last result) -> next match starts after a short count or Enter -> champion. — Also (mockup v4): the main menu's Local panel, beside its controller seats, shows a third card TOURNAMENT 2-16 names next to SINGLES/DOUBLES, and its description mentions tournaments.
- [ ] **F7** Build the option a person approves on concept K1's page: Gauntlet mode: back-to-back matches against CPUs, pick a starting rank, harder each win, ends on a loss | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/over.rs, crates/hst/src/play/save_game.rs, RELEASE_NOTES.md — approved (https://claude.ai/artifact/YW7UZY5G6fjGKVyb2DfJUq): option A: rank ladder, built as real in-game UI (Gauntlet row on the main menu, start-rank pick, between-match ladder screen, run-over result with best run)
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

### Stretch

- [~] **P6** Serve details, lets — user 2026-10-16: get a let serve by driving the real game with the virtual pad (tools/vpad.py, as P11k4/k5 do), recording with PINE; vary the server's character, serve power/aim and position until a serve clips the net cord and lands in the box. Then port and verify the let path against that recording. Time limit: stop after 2 hours of trying for a let; if none, write what was tried in the journal and re-block with that — user 2026-10-16: don't play rallies out: save a state just before the serve (scratch slot 8/9) and reload it after each serve that isn't a let, then serve again with a new character/power/aim/position — user 2026-10-16: Carol probably can't hit a let; serve with other characters — user 2026-10-16: try the expert characters for the let | files: crates/hst-sim/src/serve.rs, crates/hst-play/src/play.rs, crates/hst-sim/src/ball.rs | test: serve.rs BLOCKED: user 2026-11-16: keep blocked until the user unblocks it
- [~] **M133** **Debug clip bind** (user 2026-10-19, dev builds only): while a match plays keep a ring of snapshots (one a second, last 60, `play/snapshot.rs`) plus every tick's pads; a bind (F9) writes the oldest snapshot + the inputs since to `context/clips/<time>.clip`. A test helper loads a clip and replays it headless frame by frame (per-tick `state_hash` checks it replays the same), so a bug report like the CPU partner not hitting an easy ball can be replayed with probes attached. Not in release builds. | files: crates/hst-play/src/play/snapshot.rs, crates/hst-play/src/play/tick_input.rs, crates/hst-play/src/play.rs BLOCKED: user 2026-11-16: keep blocked until the user unblocks it
- [~] **P126** Practice-mode exceptions (T8; only the one-player ball machine of M2l reaches them): practice's side pick between aim candidates and its red-marker timeout, the shot effects' practice-only exception, the swing's practice exception (solo with player 1 hitting). Port them for the lobby ball machine | files: crates/hst-play/src/play.rs, crates/hst-sim/src/shot.rs, crates/hst-sim/src/swing.rs | journal: 2026-10-21-repo-audit BLOCKED: user 2026-11-16: keep blocked until the user unblocks it

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
