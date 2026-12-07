# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B966** Keyboard Enter/NumpadEnter on the main menu chooses the highlighted tile instead of opening Settings (user 2026-12-07; reverses B842's Enter=Start there). Drop Enter/NumpadEnter from START_KEYS (N stays Start), fix the module doc and the legend so it no longer shows Enter as Settings, and update tests (start_settings tests, step_sys k.name). Check: test that Enter on the main menu selects the tile and N still opens Settings; other menus already treat Enter as select. | files: crates/hst/src/play/main_menu/start_settings.rs, crates/hst/src/play/main_menu/step_sys.rs, crates/hst/src/play/main_menu/** | test: start_settings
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
