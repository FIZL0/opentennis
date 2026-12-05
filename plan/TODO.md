# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B932** Resuming a saved match in an online lobby ('Continue' lobby, Resume button): 1P's card shows 'Press to join' but 1P can't rejoin its seat, and the saved players can't be changed. Seen: Doubles save, 1P empty, 2P-4P Computer showing Random '?' cards with Hand ? (the saved characters aren't shown either). New: the seats open filled with the save's players (their characters, costumes, hands, CPU tiers). The machine's pad rejoins 1P with ✕ ('Press to join' works). Any seat may change its character, costume and hand or swap human/CPU before Resume; the score, court, umpire and rules stay the save's. Check: online menu tests: open a doubles save in the lobby → seats show the saved characters, ✕ from the pad takes 1P, changing 2P's character before Resume plays the save with the new character at the saved score. | files: crates/hst/src/play/main_menu/online/open.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/continue_screen.rs | test: online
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

- [ ] **B935** (follow-up, normal) Online Tournament and team-up lobbies (Challenge, Gauntlet, Daily): ○ out of them still leaves (asking with others in), so the next tile makes a fresh lobby; keep them across menus like Match's lobby while Online is on (found in B929's review: keepable() leaves them out, each has its own page flow back) | files: crates/hst/src/play/main_menu/online/kept.rs, crates/hst/src/play/main_menu/online/cup.rs, crates/hst/src/play/main_menu/online/team.rs | after: B929 | test: online
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
