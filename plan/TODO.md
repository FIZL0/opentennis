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

- [ ] **B1016** (follow-up, normal) Instant replay still shot (0x52): draw the original's radial speed lines over the picture while it holds (B1014 saw them on every still shot; ours has none). Presentation: match by eye beside a PCSX2 screenshot. | files: crates/hst-play/src/play/replay_camera.rs, crates/hst-base/** | after: B1014
- [ ] **B1022** (follow-up, normal) Instant replays (user, live test 2026-12-08): the replay seems to start late in the rally, cuts between cameras too quickly, and seems to lack the original's camera angles and slow motion. Compare a replay of ours side by side with the original's (PCSX2, slot 5, forced replays) for when it starts, how long each shot is held, and where slow motion kicks in, and match by eye. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/replay_camera.rs | after: B1015
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
