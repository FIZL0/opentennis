# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B990** (follow-up, normal) Check which replay cameras count as far for the replay smash burst's 0.5 smaller clods: the spec says camera modes 6..10 (five close-ups) but ReplayCamera::close_up covers four shots; B984 uses !close_up() | files: crates/hst-play/src/play/replay_camera.rs, crates/hst-play/src/play/bounce_debris.rs | after: B984
- [ ] **B991** (follow-up, normal) Record a forced grass replay's first-bounce blades (size, spins, motion, aging) and clay clods from PCSX2 and make the replay bounce debris pool bit-exact against it; B984 ported it from the spec and checked only draw counts | files: crates/hst-sim/src/effect.rs, crates/hst-sim/tests/bounce_debris.rs | after: B984
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
