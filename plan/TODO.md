# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B830** (follow-up, high) Daily challenge: after quitting a match back to the Daily challenge page, the row cursor (hand/arrow) draws as a stretched pink sliver across the rows instead of its normal shape (user screenshot context/notes/uploads/20261202-084652-image.png). Likely the Tex::Cursor quad or its texture/mesh is stale or overwritten after the match tears down. Reproduce with a --shot run that plays a daily match, quits, returns; fix; check whether other menu pages show the same after a quit; add a test that the cursor quad keeps its size/UVs after returning from a match. | files: crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu.rs
- [ ] **B831** (follow-up, high) Online lobby: moving the cursor up/down in a popup menu (Team up, Kick, Leave the lobby?, Download?, Keep the mods?) also moves the focus on the lobby behind it, so after the popup closes a different background row is focused. The popups draw with the page's shared selection (m.sel in rows_popup calls) instead of a popup-only row. Give each popup its own selection, keep the background's focus where it was when the popup opened, restore it on close. Test: open each lobby popup, move down, close; the background focus is unchanged. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online/arrange.rs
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
