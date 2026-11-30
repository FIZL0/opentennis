# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **F8** Build the option a person approves on concept K2's page: Tournament mode: named entrants, random draw, offline and online | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/tournament.rs, crates/hst/src/play/online.rs, crates/hst-play/src/play/save_game.rs BLOCKED: waiting for your OK on https://claude.ai/artifact/T22TipUiwAnh5PnjjpRKMm (asked 2026-11-29 22:02)
- [~] **F7** Build the option a person approves on concept K1's page: Gauntlet mode: back-to-back matches against CPUs, pick a starting rank, harder each win, ends on a loss | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/over.rs, crates/hst/src/play/save_game.rs, RELEASE_NOTES.md BLOCKED: waiting for your OK on https://claude.ai/artifact/YW7UZY5G6fjGKVyb2DfJUq (asked 2026-11-29 22:01)
- [ ] **F6** Character select: on the Random card, let a computer player's costume pill (L1/R1, taps) choose a costume too, which sets its difficulty (costume = difficulty, there is no difficulty setting). Default stays Costume ? = fully random as now; picking Costume N makes roll_random draw only the character and keep costume N (clamped to that character's costumes; a one-costume mod gets its one). Pill/cards show 'Costume N' instead of 'Costume ?' once picked, and the COM rank line can show for it. Humans on Random unchanged unless trivial to share. Check: a main_menu test that a COM on Random with costume 2 picked rolls a character with costume index 1, and with none picked still rolls random costumes; --shot HST_MENU=coms-random shows the pill. Release note line. | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/assign.rs, RELEASE_NOTES.md | test: main_menu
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
