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

- [ ] **F11** (follow-up, normal) Online tournament: a watcher (or guest) who leaves while a cup match loads must not stall it. Netplay's start waits for every watcher's Loaded, read from the room's names at the start, so drop a peer that leaves from that wait. Check: a netplay test where a watcher leaves before Loaded and the match still starts. | files: crates/hst-play/src/play/netplay.rs | after: F9
- [ ] **F9b** (follow-up, normal) Finish the live online cup check that F9a started: three local instances over LAN (HST_KEYS=@FILE driver, see F9a's journal), play the 4-entrant cup on to the champion. Check each machine records the result, everyone comes back from the results screen to the Standings with nobody stuck, both players of a semifinal pick at the same time, and the champion page and End cup take everyone back to the lobby. | files: crates/hst/src/play/main_menu/online/cup.rs, crates/hst-base/src/net.rs | after: F9a
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
