# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B855** Doubles cup: a team is the same two people for the whole cup (user 2026-12-02). B854 put each team's pair on one side of the select (1P+2P, 3P+4P). Now make the pairing stick: when a team first picks, remember which two players (pads) are that team, and from the next match on seat those same two together on that team's side without anyone re-joining or swapping. Remove or change the setup text in tour_screen.rs that says 'one person for both or one each' so it says a team is two people. Check: a test plays two rounds of a two-human-team doubles cup and asserts each team's two pads stay partners on its side in round 2. | files: crates/hst/src/play/tournament.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/assign.rs, crates/hst/src/play/main_menu/roster/**, crates/hst/src/play/main_menu/tests/tour_setup.rs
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
