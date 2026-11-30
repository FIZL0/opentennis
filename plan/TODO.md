# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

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

- [ ] **F9** (follow-up, normal) Online tournament (concept K2 option A, the person's mockup v3/v4): the online lobby's Singles/Doubles switch gets a third choice, Tournament. The host types the names (or each guest's lobby name is an entrant), draws with the cup's own seed and sends the cup to every machine; matches play one after another between the entrants on their own machines, others spectate; the Standings show on every machine between matches; no late joins. Reuse play::tournament (Cup, to_text/from_text) and main_menu/tour.rs's flow; offline Tournament landed in F8. Check: two local instances over the relay play a 4-entrant cup to a champion, both showing the same bracket. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst-play/src/play/netplay.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/tournament.rs | after: F8
### Stretch

- [~] **P6** Serve details, lets — user 2026-10-16: get a let serve by driving the real game with the virtual pad (tools/vpad.py, as P11k4/k5 do), recording with PINE; vary the server's character, serve power/aim and position until a serve clips the net cord and lands in the box. Then port and verify the let path against that recording. Time limit: stop after 2 hours of trying for a let; if none, write what was tried in the journal and re-block with that — user 2026-10-16: don't play rallies out: save a state just before the serve (scratch slot 8/9) and reload it after each serve that isn't a let, then serve again with a new character/power/aim/position — user 2026-10-16: Carol probably can't hit a let; serve with other characters — user 2026-10-16: try the expert characters for the let | files: crates/hst-sim/src/serve.rs, crates/hst-play/src/play.rs, crates/hst-sim/src/ball.rs | test: serve.rs BLOCKED: user 2026-11-16: keep blocked until the user unblocks it
- [~] **M133** **Debug clip bind** (user 2026-10-19, dev builds only): while a match plays keep a ring of snapshots (one a second, last 60, `play/snapshot.rs`) plus every tick's pads; a bind (F9) writes the oldest snapshot + the inputs since to `context/clips/<time>.clip`. A test helper loads a clip and replays it headless frame by frame (per-tick `state_hash` checks it replays the same), so a bug report like the CPU partner not hitting an easy ball can be replayed with probes attached. Not in release builds. | files: crates/hst-play/src/play/snapshot.rs, crates/hst-play/src/play/tick_input.rs, crates/hst-play/src/play.rs BLOCKED: user 2026-11-16: keep blocked until the user unblocks it
- [~] **P126** Practice-mode exceptions (T8; only the one-player ball machine of M2l reaches them): practice's side pick between aim candidates and its red-marker timeout, the shot effects' practice-only exception, the swing's practice exception (solo with player 1 hitting). Port them for the lobby ball machine | files: crates/hst-play/src/play.rs, crates/hst-sim/src/shot.rs, crates/hst-sim/src/swing.rs | journal: 2026-10-21-repo-audit BLOCKED: user 2026-11-16: keep blocked until the user unblocks it

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
