# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B830** (follow-up, high) Daily challenge: after quitting a match back to the Daily challenge page, the row cursor (hand/arrow) draws as a stretched pink sliver across the rows instead of its normal shape (user screenshot context/notes/uploads/20261202-084652-image.png). Likely the Tex::Cursor quad or its texture/mesh is stale or overwritten after the match tears down. Reproduce with a --shot run that plays a daily match, quits, returns; fix; check whether other menu pages show the same after a quit; add a test that the cursor quad keeps its size/UVs after returning from a match. | files: crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu.rs
- [ ] **B831** (follow-up, high) Online lobby: moving the cursor up/down in a popup menu (Team up, Kick, Leave the lobby?, Download?, Keep the mods?) also moves the focus on the lobby behind it, so after the popup closes a different background row is focused. The popups draw with the page's shared selection (m.sel in rows_popup calls) instead of a popup-only row. Give each popup its own selection, keep the background's focus where it was when the popup opened, restore it on close. Test: open each lobby popup, move down, close; the background focus is unchanged. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online/arrange.rs
- [ ] **B832** (follow-up, high) Gauntlet and tournament: (1) the Back key legend says "Save & quit" on the gauntlet's Ladder page and the tournament's Standings page; make it just "Quit". (2) Gauntlet: Quit opens the same confirm the tournament has (Save and Quit / Quit without Saving / Cancel), so you can bail: Quit without Saving ends the run and deletes its save (Continue no longer lists it), as tournament does. (3) Gauntlet Ladder: drop the "Choose your player  >" pill; use a bottom-right Play button like the online lobby's, in its proper place in the focus order (last, after the ladder rows, reached by moving down/right as in the lobby), clickable/touchable, and Start on the controller presses it too. Laid out for any aspect ratio. Tests: legend labels; gauntlet quit-without-saving removes the save; Play is last in focus order; Start triggers it. | files: crates/hst/src/play/main_menu/gauntlet/step.rs, crates/hst/src/play/main_menu/gauntlet/draw.rs, crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/tour.rs
- [ ] **B832a** (follow-up, high) Gauntlet and tournament quit: the Back legend says "Save & quit" on the gauntlet Ladder and tournament Standings pages; make it "Quit". Gauntlet Quit opens the same confirm the tournament has (Save and Quit / Quit without Saving / Cancel); Quit without Saving ends the run and deletes its save (Continue no longer lists it). Tests: legend labels; gauntlet quit-without-saving removes the save. | files: crates/hst/src/play/main_menu/gauntlet/step.rs, crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/tour.rs
- [ ] **B832b** (follow-up, high) Gauntlet Ladder Play button: drop the "Choose your player  >" pill; a bottom-right Play button like the online lobby's, last in the focus order (after the ladder rows, reached as in the lobby), clickable/touchable, and Start on the controller presses it. Any aspect ratio. Tests: Play last in focus order; Start triggers it. | files: crates/hst/src/play/main_menu/gauntlet/draw.rs, crates/hst/src/play/main_menu/gauntlet/step.rs | after: B832a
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
