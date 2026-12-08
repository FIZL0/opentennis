# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **T151** (follow-up, normal) make the mouse tests in crates/hst/src/play/main_menu/pointer/tests.rs that drive the pointer system (resting_mouse_keeps_the_pads_cursor and the two others taking MOUSE_TESTS) insert pointer::PinnedView(1.0), as T150 did for the profile tests: they read the process-wide Menu Size and view that parallel tests change | files: crates/hst/src/play/main_menu/pointer/tests.rs | after: T150
- [ ] **B993** (follow-up, low) Fix the replay smash burst's 'far' doc comments in effect.rs: the smaller clods apply under every replay shot except the wide tracking shots 6..10 (measured in B990), not 'a far shot (not a close-up)' | files: crates/hst-sim/src/effect.rs | after: B990
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
