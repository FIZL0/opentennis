# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B936** (follow-up, high) Online lobby: one Mode menu and touch pad overlaps on phones (split into B936a, B936b) | files: crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online/cup_format.rs, crates/hst/src/play/main_menu/online/popup_focus.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/draw.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/safe_reach.rs, crates/hst-play/src/play/touch_pad.rs | test: online
- [ ] **B936a** (follow-up, high) Online lobby: one Mode menu, not two. Mode (triangle) opens Team up, and picking Tournament opens a second Singles/Doubles/Back popup (screenshots context/notes/uploads/20261205-100854-IMG_2762.png, IMG_2763.png). Put Tournament: Singles and Tournament: Doubles rows in the Team up list itself, cursor opening on the current mode, and drop the second popup on this path. Check: online menu test: lobby Mode, pick Tournament: Doubles in one popup, lobby on a Doubles cup with no second popup open. | files: crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online/cup_format.rs, crates/hst/src/play/main_menu/online/popup_focus.rs, crates/hst/src/play/main_menu/online.rs | test: online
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
