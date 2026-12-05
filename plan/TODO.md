# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B936** (follow-up, high) Online lobby: one Mode menu and touch pad overlaps on phones (split into B936a, B936b) | files: crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online/cup_format.rs, crates/hst/src/play/main_menu/online/popup_focus.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/draw.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/safe_reach.rs, crates/hst-play/src/play/touch_pad.rs | test: online
- [ ] **B936b** (follow-up, high) Online lobby on a phone with the touch pad: the pad's Start button and its 'Start' word sit on the header's Publish button (reads 'PubliStart'), the X button's 'Change Character' word overlaps the Start-match button, and the Team up popup's top runs into the header row (screenshot context/notes/uploads/20261205-100854-IMG_2762.png). Lay the lobby header and Start-match button clear of the pad's shoulder row and face buttons (B924's safe area), and centre popups under the header. Check: --shot of the lobby with the touch pad on at 19.5:9 and 16:9, Mode popup open: no pad label over a lobby button, popup clear of the header. | files: crates/hst/src/play/main_menu/online/draw.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/safe_reach.rs, crates/hst-play/src/play/touch_pad.rs | test: online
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
