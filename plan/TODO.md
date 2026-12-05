# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F83** Turn the between-point dissolve (F63, parked by F66) back on so the user can try it: uncomment app.add_plugins(cutaway_dissolve::plugin) in play.rs and drop the #[allow(dead_code)] + parked comments. Check: tools/check.sh -p hst-play cutaway_dissolve | files: crates/hst-play/src/play.rs, crates/hst-play/src/play/cutaway_dissolve.rs
- [ ] **B941** Sakuragaoka: the stage's soccer ball (the passing/rolling ball prop, likely npc.rs type 15 'passing ball' and its routes) has a broken shadow and bounces off in the wrong direction compared with the original (user 2026-12-05). Find the prop, compare side by side with PCSX2 on the same court (tools/screenshot.sh vs --shot, several frames through a pass), fix its route/heading so it travels and bounces the way the original does, and fix its shadow (shape, place, follows the ball through bounces). Check: side-by-side shots in context/, journal notes; replay tests stay bit-exact. | files: crates/hst-sim/src/npc.rs, crates/hst-play/src/stage.rs, crates/hst-base/src/shadow.rs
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
