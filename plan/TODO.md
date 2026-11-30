# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **R15** Map the original Hot Shots Challenge mode as a spec for a remaster port: the ladder of matches (challenge.csv rows, COM number), each match's opponent, costume, forced AI level and strategy byte (setup word), court, umpire, sets/games and any special rules or win conditions, what each win unlocks (characters, costumes, courts) and how progress is saved, the challenge texts and the Challenge/Training loading hints and their challenge-state overrides. Clean-room: SPEC.md in the journal, no code. End with a proposed split into F tasks (menus are ours to design; match setup must be exact; reuse the Gauntlet mode's run flow where it fits). Check: SPEC.md covers every challenge.csv row and the audit passes | files: crates/hst-sim/src/ai.rs, crates/hst/src/loading.rs, crates/hst/src/play/main_menu.rs
- [ ] **F10** (follow-up, high) Tournament: players pick their character when it's their turn to play (person's decision, mockup https://claude.ai/artifact/4W48mfWshkBdimtTPn34RF). F8 landed with a random character drawn per entrant at the draw and no character select; replace that: from Standings, Next match opens the usual character select (Screen::Chars/Confirm) for just that match's two entrants, any controller, their names on the cards; a computer entrant's side is picked at random; then the match starts. Drop Cup's drawn picks (keep old saves loading). Check: tournament tests + an HST_MENU shot of the pick for a Standings next match. | files: crates/hst/src/play/tournament.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu.rs, crates/hst-play/src/play/save_game.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **F9** (follow-up, normal) Online tournament (concept K2 option A, the person's mockup v3/v4): the online lobby's Singles/Doubles switch gets a third choice, Tournament. The host types the names (or each guest's lobby name is an entrant), draws with the cup's own seed and sends the cup to every machine; matches play one after another between the entrants on their own machines, others spectate; the Standings show on every machine between matches; no late joins. Reuse play::tournament (Cup, to_text/from_text) and main_menu/tour.rs's flow; offline Tournament landed in F8. Check: two local instances over the relay play a 4-entrant cup to a champion, both showing the same bracket. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst-play/src/play/netplay.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/tournament.rs | after: F8 — Characters: picked by the two players when it's their match (F10 does it offline); online the two entrants pick in the character select on their own machines before each match, spectators wait. Mockup v5: https://claude.ai/artifact/4W48mfWshkBdimtTPn34RF
### Stretch

- [~] **M133** **Debug clip bind** (user 2026-10-19, dev builds only): while a match plays keep a ring of snapshots (one a second, last 60, `play/snapshot.rs`) plus every tick's pads; a bind (F9) writes the oldest snapshot + the inputs since to `context/clips/<time>.clip`. A test helper loads a clip and replays it headless frame by frame (per-tick `state_hash` checks it replays the same), so a bug report like the CPU partner not hitting an easy ball can be replayed with probes attached. Not in release builds. | files: crates/hst-play/src/play/snapshot.rs, crates/hst-play/src/play/tick_input.rs, crates/hst-play/src/play.rs BLOCKED: user 2026-11-16: keep blocked until the user unblocks it
- [~] **P126** Practice-mode exceptions (T8; only the one-player ball machine of M2l reaches them): practice's side pick between aim candidates and its red-marker timeout, the shot effects' practice-only exception, the swing's practice exception (solo with player 1 hitting). Port them for the lobby ball machine | files: crates/hst-play/src/play.rs, crates/hst-sim/src/shot.rs, crates/hst-sim/src/swing.rs | journal: 2026-10-21-repo-audit BLOCKED: user 2026-11-16: keep blocked until the user unblocks it

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
