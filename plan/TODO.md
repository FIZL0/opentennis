# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B950** (follow-up, high) Find a lobby with Online on doesn't show the open lobbies: on iPhone (build 2.0.1) the Find a lobby page shows the player's own hosted lobby (roster cards, code S4AK, 'Online, joinable') under the 'Find a lobby' title instead of the list of lobbies to join. Find a lobby must always open the lobby list (Screen::Lobbies), Online on or off; hosting your own lobby must not replace it. Screenshot: context/notes/uploads/20261205-211110-IMG_6987.PNG. Check: a main_menu test that turns Online on (hosting), opens Find a lobby from the clubhouse and asserts the lobby list shows the found lobbies; --shot of that state. | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/online/hosts.rs, crates/hst/src/play/main_menu/step_sys.rs, crates/hst/src/play/main_menu.rs — Retry: the merge failed only on main's own breakage (clippy field_reassign_with_default in menu tests, then wasm unused touch_act); T45 fixed main 2026-12-06 00:34. Rebase your wip branch on main and re-run the gate.
- [ ] **B945** Spamming emotes in the online lobby restarts them: a new emote must wait until the current one has finished, as in a match. Check: a test that a second flick during an emote is ignored (or queued) until it ends. | files: crates/hst/src/play/main_menu/plate_emote.rs, crates/hst/src/play/main_menu/previews.rs — Retry: the merge failed only on main's own breakage (clippy field_reassign_with_default in menu tests, then wasm unused touch_act); T45 fixed main 2026-12-06 00:34. Rebase your wip branch on main and re-run the gate.
- [ ] **V8** Release: bump the version where the project keeps it, per its versioning rules (agent-runner's: docs/SETUP.md#versions), move CHANGELOG.md's Unreleased entries under the new version heading, commit to main so the release workflow tags and publishes it. Check: the release workflow passed (gh run list) and gh release view shows the new tag | after: all
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B959** (follow-up, normal) Online runs launched with --fps 120 ran at 240 fps (logged 'fps cap 120'); offline honours it. Find why the online match ignores the frame cap and fix it (B958 journal) | files: crates/hst-base/src/graphics.rs, crates/hst/src/main.rs
- [ ] **B960** (follow-up, normal) Online desync check formats the whole match state as text every 30 ticks (~130 us on desktop, a spike on phones): hash the state without building the text, keeping desync reports (B958 journal) | files: crates/hst-play/src/play/rollback.rs, crates/hst-play/src/play/snapshot.rs | test: rollback
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
