# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B859b** Random doubles pairing (user 2026-12-02): on Draw, shuffle the people list with the menu RNG (main_menu dice(), never the sim RNG) into teams of two; an odd one out partners a computer player (empty mate); teams stay together all cup; then Cup::draw places entrants randomly. Plan: Entry::paired(seed) -> Entry (doubles: shuffle people_names() with Dice, set_people on a clone; singles: clone), and tour_drawn_cup = Cup::draw(entry.paired(dice()), dice()). Rewrite tests/tour_teams.rs four_names_make_two_teams to not assume input-order pairs. Check: test that a 6-person doubles cup makes 3 teams of 2 from those 6 names, each used once, and two seeds give different pairings/brackets. | files: crates/hst/src/play/tournament.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/tests/tour_setup.rs, crates/hst/src/play/main_menu/tests/tour_teams.rs | test: tour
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
- [ ] **B866** (follow-up, normal) Online doubles host with the people list (B859a review): Entry::set_people rebuilds every doubles entrant with Entrant::person, so remove/rename/toggle on an online host can drop a friend's peer; and Line::Name(k) is now a person index while cup_guest_line/guest_line take entrant indices (wrong line hides its x in doubles). Keep peers through set_people and map person->entrant for guest checks. Check: a tour_setup test with an online friend on a doubles line surviving a removal above it. | files: crates/hst/src/play/tournament.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/tests/tour_setup.rs | after: B859b | test: tour
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
