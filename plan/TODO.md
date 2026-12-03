# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F65** Tournament: the drawn-cup page shown after Draw (before Start) lists teams and first-round matches as plain text cards. Replace it with a real bracket: reuse the in-cup bracket renderer (places/draw_bracket: faces, name plates, link lines, rounds closing on the cup) with every later round empty, keep Start / Re-draw / Change players below it. Doubles shows each team's pair of faces in its plate. Any aspect ratio, uniform scale. Check: --shot of the drawn page at 4, 8 and 16 entrants, 16:9 and 4:3. | files: crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/tour.rs
- [ ] **F64** Tournament setup: Right on the people list (left column) jumps the cursor to the right-hand panel (count, Singles/Doubles, cup size, rules, Draw), Left jumps back, keeping the row nearest in height. Today the panel is only reachable by scrolling down past the names. Wide layout only; narrow stays one list. Check: a test in tests/tour_setup.rs presses Right on a name row and lands on a panel row, Left returns. | files: crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/tests/tour_setup.rs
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
