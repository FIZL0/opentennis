# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F110** Edit Touch Layout works from Settings > Touch Controls outside a match too, not only from the pause menu in a match. Today the row is locked ('In match') unless touch_pad::in_match() && shown(). Outside a match, Edit opens the editor over the menu backdrop (or a still court view) with the stick and buttons drawn, same drag/size/Reset/Done as in a match; Done saves to settings and returns to the Touch Controls page, Back undoes unsaved moves. Drop the locked help text. Check: options test that TouchEdit isn't locked on a touch screen with no match; a --shot of the editor opened from the menu on a phone-sized window; in-match editing from pause still works. | files: crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu/pause.rs, crates/hst/src/play/main_menu.rs, crates/hst-play/src/play/touch_pad.rs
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
