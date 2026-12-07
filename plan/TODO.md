# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **V9** Release: bump the version where the project keeps it, per its versioning rules (agent-runner's: docs/SETUP.md#versions), move CHANGELOG.md's Unreleased entries under the new version heading, commit to main so the release workflow tags and publishes it. Check: the release workflow passed (gh run list) and gh release view shows the new tag | after: all | held: yes
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **T123** (follow-up, normal) keep the hst-play test binary under about 1.5 GB when the gate runs it: its heavy tests (netplay match tests, fifty_hz recording tests, save_game, each 500 MB to 1.2 GB when run alone) overlap and reach 2.6-3 GB, which made the merge's memory watch end the run (T48-T59 found no single test growing); let at most one or two of them run at once through a shared test lock (like fifty_hz's existing EU_DISC lock) in a new heavy_tests module; measured per-test peaks are in T58's journal | files: crates/hst-play/src/play/netplay.rs, crates/hst-play/src/play/fifty_hz.rs, crates/hst-play/src/play/save_game.rs, crates/hst-play/src/play/heavy_tests.rs — Retry: the first pass landed as part and T128 finished its follow-up. Finish what is left (the heavy_tests lock across netplay, fifty_hz and save_game) or tick it if that is already done.
- [ ] **B964** (follow-up, normal) Menus: a click that opens another window (Save Bug Report's folder, a link) can leave the left mouse button held in the game, so the next click does nothing: release mouse buttons when the game window loses focus, as Bevy already does for keys. Check: a pointer test that a press, focus loss, then a press again acts both times. | files: crates/hst/src/play/main_menu/pointer/system.rs, crates/hst/src/play/main_menu/pointer/tests.rs
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
