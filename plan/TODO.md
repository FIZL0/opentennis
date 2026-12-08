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

- [ ] **B1015** (follow-up, normal) Instant replay close-ups 0x37, 0x3d, 0x41 (and 0x3e/0x43/0x45/0x47/0x4d less) sit 0.3-1.3 m off the original's eye on its own recorded frames (median, every_replay_shot_on_the_games_frames); find which channel or frame differs and match by eye. | files: crates/hst-sim/src/cutaway.rs, crates/hst-sim/tests/replay_camera.rs | after: B1014
- [ ] **B1023** (follow-up, normal) Instant replay still shot speed lines: draw them under props and players but over the sky and court floor, as the original does (B1016 draws them over the whole 3D picture). Presentation: by eye beside a PCSX2 screenshot. | files: crates/hst-play/src/play/replay_camera/speed_lines.rs, crates/hst-base/** | after: B1016
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
