# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B921** (follow-up, high) Button prompt icons always match the device in use. Online Mode/Swap team button (top bar of the online lobby and select) shows the wrong glyph, and shows keyboard keys while playing on a controller. Fix: the glyph style comes from the device that last pressed (pad -> pad glyphs, keyboard -> keys), the same rule everywhere a prompt is drawn; check the lobby's Mode/Swap team pill picks the right glyph number (lobby △ vs select □) and style. Sweep every frame::page_glyph / legend::Style caller for the same mismatch. Check: shots of the online lobby and select with a pad seated show pad glyphs, with keyboard show keys; a test in online/tests.rs for the glyph style per seated device. | files: crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/frame.rs, crates/hst/src/play/main_menu/legend.rs, crates/hst-play/src/play/legend.rs, crates/hst/src/play/main_menu/online/tests.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **B896** (follow-up, normal) Reply on GitHub issue 4 (players invisible on Adreno 740) once a release with B895 is out: ask the reporter to delete debug.txt and confirm the players show; close it when they do | files: research/journal/2026-12-03-b895-adreno-uniform-skins/README-FINAL.md | after: B895 BLOCKED: Waits for the next release with the Adreno fix, then reply on issue 4 (asked 2026-12-03 17:58) BLOCKED: (until version:1.11.0) Reply on issue 4 once a release with the Adreno fix is out
- [ ] **B922** (follow-up, normal) Online lobby: guests get a status line when the host steps away from its own lobby it kept open (and when it's back), so a Ready that starts nothing is explained (B919 marks the host away; only the host's menu shows stepped-away notes) | files: crates/hst/src/play/main_menu/online/kept.rs, crates/hst/src/play/main_menu/online/events.rs, crates/hst/src/play/main_menu/online/kept_tests.rs | after: B919
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
