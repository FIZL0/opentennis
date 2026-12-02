# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B821** Main menu: remove the Rematch tile; the last match played this session shows instead as the first entry on the Continue page (Rematch: singles/doubles, court, the players), which replays it with the same setup as the tile did. Continue's tile line counts it with the saved games. Check: tests that the main menu has no Rematch row and Continue lists the last match first and starts it; shots of the main menu and Continue page at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/clubhouse/tiles.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/continue_screen.rs | after: B817
- [ ] **B817** Main menu: the Start button (Enter/Start on pads, the legend shows it) opens Settings from the main menu, and back returns to the main menu on the tile that was highlighted. Rename the main menu's Extras tile to Donate (the page it opens keeps its Support my work row and Ko-fi link; its title says Donate too; wording per the donate rule: support my work, never the game). Check: tests for Start → Settings → back, and the tile name; shot of the main menu at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/clubhouse/tiles.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/extras.rs, crates/hst/src/play/main_menu/menu_main_step.rs | after: B816c
- [ ] **B816** Menu look fixes (split into B816a, B816b, B816c) | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/frame.rs, crates/hst/src/play/main_menu/render.rs | after: B815
- [ ] **B816c** Main menu tile order: Match goes top left and Continue bottom right (now Continue is top left, Match top right); the rest keep their order. Cursor start, back-out return and pointer hit areas follow. Check: test of the new order; shot at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/home.rs | after: B816b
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
