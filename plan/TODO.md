# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B926** Roster (character select): a pad's Start starts the match. Today Start opens the name picker there (names.rs name_step, k.name). New: Start locks every human seat's highlighted character (seats already locked stay as they are) and goes on exactly as the last ✕ on the select would: same next screen or match start, same CPU fill-in. Online lobbies: only the seat's own pick, as ✕ does there. The name picker moves to L3 on a pad. The keyboard's N and tapping the name tag still open it. Update the legend/foot hints that say Start opens names. Check: menu tests that Start on the select with picks hovered reaches what ✕-locking every seat reaches (singles and doubles), L3 opens the picker, names.rs tests moved from k.name to the new press. | files: crates/hst/src/play/main_menu/names.rs, crates/hst/src/play/main_menu/menu_chars_step.rs, crates/hst/src/play/main_menu/step_sys.rs, crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/roster.rs | test: names
- [ ] **B925** Clubhouse: the controller can't reach a wide tile (Daily when it spans both columns). Down from Gauntlet or Challenge goes past Daily to Mods or Find a lobby, and up from them goes past it too. Cause: online.rs pill_step measures how far off-line a tile is from the tile's centre. A wide tile's centre sits between the columns, so its sideways cost (2*half a column) loses to the tile two rows down. Fix: measure the sideways offset to the tile's nearest edge (0 when the tile's span covers the from-centre), not to its centre. Check: a clubhouse test with an odd tile count (wide last tile plus foot tiles): down from each top-row tile lands on the wide tile, down from it reaches a foot tile, up from either foot tile lands on it. Keep the other pill/lobby moves the same (existing tests pass). | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/clubhouse/tests_hover.rs | test: clubhouse
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **B896** (follow-up, normal) Reply on GitHub issue 4 (players invisible on Adreno 740) once a release with B895 is out: ask the reporter to delete debug.txt and confirm the players show; close it when they do | files: research/journal/2026-12-03-b895-adreno-uniform-skins/README-FINAL.md | after: B895 — v2.0.0 is out and includes B895 BLOCKED: Waiting on the GitHub reporter to confirm players show in v2.0.0; close issue 4 when they do (asked 2026-12-05 00:46)
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
