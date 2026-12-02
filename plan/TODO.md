# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B814** (follow-up, high) Pressing Challenge on the home menu shows a 3D model of Carol floating over the Daily tile during the change of page, and on the Challenge page the opponent card's preview box (Match conditions panel, left of the stats) stays empty light blue with no model. The opponent's 3D preview should show in that box, sized to it, and never on the home menu. Check: shot of the home menu as Challenge is pressed (no model) and of the Challenge page (the highlighted match's opponent in the box), at 16:9 and 4:3. Also check that the Match conditions panel follows the highlighted row (shot showed the cursor on No. 2 vs Jun while the panel showed No. 1 Ashley). | files: crates/hst/src/play/main_menu/previews.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/challenge_cards.rs, crates/hst/src/play/main_menu/home.rs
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
