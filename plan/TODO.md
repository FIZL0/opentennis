# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B858** Gauntlet Setup page: with a controller the bottom settings row (COM handicap, Offbeat Rules, Mod opponents) can't be reached. Make the d-pad/stick focus order follow the layout as drawn, at any width: left/right along a row, up/down between the two strip rows and to Play, so every cell and Play can be reached and left in both directions. Also remove both handicap cells (Your/Your team handicap and COM handicap) from the Gauntlet setup and its summary line; runs play with no handicap (a saved run with a handicap set plays with none). Check: a test walks the strip with d-pad presses from the first cell and reaches every cell and Play, at a wide and a narrow (two-row) layout; existing gauntlet tests pass. | files: crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/gauntlet/**, crates/hst/src/play/main_menu/menu_impl.rs
- [ ] **B857** Character select cursor: (1) after adding a CPU and pressing back, the cursor disappears; it should stay on the same player card. (2) Each time P1 picks a character, or adds a CPU, P1's cursor moves to the next player card. Check: menu tests in com_join/card_remove cover back-after-CPU keeps the cursor on that card, and pick/add-CPU advance it to the next card. | files: crates/hst/src/play/main_menu/com_join.rs, crates/hst/src/play/main_menu/card_remove.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/roster/card.rs, crates/hst/src/play/main_menu/tests/com_join.rs, crates/hst/src/play/main_menu/tests/card_remove.rs | test: com_join
- [ ] **B856** (follow-up, high) Doubles cup: each team is two named people, not one name. Who's playing? in a doubles cup takes names in pairs (Team 1: two names, Team 2: two names, …; a computer team stays Computer). The select shows the team label over each pair and each person's name on their own card, e.g. over 1P/2P 'Team 1' with cards 'ass' and 'Maui', over 3P/4P 'Team 2' with 'gaming' and 'Gabe' (the user's screenshot context/notes/uploads/20261202-222428-image.png wrongly shows one typed name per team: 'ass' over 1P/2P and 'Maui' over 3P/4P). The draw, Standings and bracket show a team as 'ass & Maui'; the match's --names passes all four names in seat order. Saved cups that have one name per team still load (that name becomes the first person's, the second is blank). Check: tour_teams test types four names, draws, and asserts the select's team lines and the four card names and the --names flag; --shot of the doubles cup select at 16:9 and 9:16. | files: crates/hst/src/play/tournament.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/roster/teams.rs, crates/hst/src/play/main_menu/roster/pairs.rs, crates/hst/src/play/main_menu/tests/tour_teams.rs, crates/hst/src/play/main_menu/tests/tour_setup.rs | test: tour_teams
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **B850** (follow-up, normal) Menu hand pink sliver after an early match quit: check the GPU side the mode switch keeps (skin buffers, mesh slabs, uploaded textures). B830a ruled out every main-world cause: the menu builds a new hand after each match. Capture with the renderer on: quit mid court flyover (no start-key skip), then a page change inside the menu frame by frame | files: crates/hst/src/play/main_menu/cursor.rs, crates/hst-play/src/mode.rs | after: B830a BLOCKED: not reproduced: a per-frame capture after a quit about 3 s into a daily and a page walk show a normal hand; quitting mid-flyover not reached (intro ends under the loading cover); a standalone Bevy probe rules out a stale vertex slab. Unblocks with a user capture/screenshot of the sliver plus platform, renderer, settings and the steps (mode, when quit, which page) (asked 2026-12-02 11:29)
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
