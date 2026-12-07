# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F96** Offbeat rules: Everyone's stats offers F–A but not S. Add S as the last choice (after A), so every player gets S in Serve, Stroke, Volley, Impact and Footwork. S (grade 6) already exists for the gauntlet's CPU overrides (gauntlet/climb.rs, cpu_override.rs): reuse that grading, don't invent values. Add 'stats-s' to the parse/flag list, the S chip in the pause tab and Confirm strip, and netplay rule strings. Check: extend everyones_stats_are_one_grade (offbeat.rs) with stats-s parse/flag and an S apply where every player's run/aim/serve match one another and are at least A's. | files: crates/hst/src/play/main_menu/offbeat.rs, crates/hst-play/src/play/offbeat.rs, crates/hst-play/src/play/offbeat/stats.rs, crates/hst-play/src/play/cpu_override.rs | test: everyones_stats_are_one_grade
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
