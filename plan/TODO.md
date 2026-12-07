# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B979** Menus at 80% on a 4K fullscreen desktop: Auto Menu Size reads the screen's real pixels, not the OS-scaled size | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/auto_size.rs, crates/hst/src/play/main_menu/auto_size_tests.rs
- [ ] **B978** Desktop Auto Menu Size is sized from the screen's physical pixels, not logical, so a 4K screen at 1.6x OS scaling gets 80% like an unscaled 4K did; restore B969's 100%-to-80% easing that B976a removed | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/auto_size.rs, crates/hst/src/play/main_menu/auto_size_tests.rs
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
