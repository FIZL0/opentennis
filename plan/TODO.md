# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B932** Resuming a saved match in an online lobby ('Continue' lobby, Resume button): 1P's card shows 'Press to join' but 1P can't rejoin its seat, and the saved players can't be changed. Seen: Doubles save, 1P empty, 2P-4P Computer showing Random '?' cards with Hand ? (the saved characters aren't shown either). New: the seats open filled with the save's players (their characters, costumes, hands, CPU tiers). The machine's pad rejoins 1P with ✕ ('Press to join' works). Any seat may change its character, costume and hand or swap human/CPU before Resume; the score, court, umpire and rules stay the save's. Check: online menu tests: open a doubles save in the lobby → seats show the saved characters, ✕ from the pad takes 1P, changing 2P's character before Resume plays the save with the new character at the saved score. | files: crates/hst/src/play/main_menu/online/open.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/continue_screen.rs | test: online
- [ ] **B929** Online lobbies: keep the same lobby while the Clubhouse's Online toggle is on. Today ○ out of a lobby leaves it unless 'Keep open' is picked (B908), so every new online tile makes a fresh lobby and shows 'Connecting to the relay: friends can't join yet' again. New: ○ out of an online lobby or its select always keeps it (B908's keep_lobby path: home, lobby and network open, stepped away), with no prompt. Any online tile reopens it (reopen_kept). The lobby is left only when the Online toggle is switched off (with a Leave/Cancel ask when other humans are in it) or the game quits. Remove the leave prompt's 'Keep open' row and its text (arrange.rs KEEP_OPEN_ROWS, draw.rs). Also: 1P can't press ○ while a computer player sits in a seat and 1P's own seat is empty ('Press to join'): ○ must always back out, whoever is seated. Check: online menu tests: ○ out keeps the lobby (same code, no new relay connect), a second online tile reopens it, the toggle off leaves (asks with another human in), ○ works with a CPU seated and 1P empty; the legend says Back there, not Leave. | files: crates/hst/src/play/main_menu/online/arrange.rs, crates/hst/src/play/main_menu/online/kept.rs, crates/hst/src/play/main_menu/online/draw.rs, crates/hst/src/play/main_menu/clubhouse/switch.rs, crates/hst/src/play/main_menu/menu_chars_step.rs, crates/hst/src/play/main_menu/legend.rs | after: B927 | test: online
- [ ] **V7** Release: bump the version where the project keeps it, per its versioning rules (agent-runner's: docs/SETUP.md#versions), move CHANGELOG.md's Unreleased entries under the new version heading, commit to main so the release workflow tags and publishes it. Check: the release workflow passed (gh run list) and gh release view shows the new tag | after: all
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

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
